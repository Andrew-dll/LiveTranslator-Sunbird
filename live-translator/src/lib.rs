use std::{
   cell::{
      Cell,
      RefCell,
   },
   collections::{
      HashMap,
      HashSet,
      VecDeque,
   },
};

use exports::sunbird::plugin::ui_handler::Event;
use sunbird::plugin::{
   gateway::{
      Filter,
      Payload,
      Subscription,
      subscribe,
   },
   host::{
      current_user,
      defer,
      now,
   },
   http::{
      Method as HttpMethod,
      Request as HttpRequest,
      fetch,
   },
   json::Value,
   log::{
      Level,
      write,
   },
   regex::{
      Pattern,
      PatternFlags,
   },
   storage,
   stores::find_message,
   types::{
      Icon,
      Place,
   },
   ui::{
      Button,
      ButtonStyle,
      Component,
      Decorator,
      Mounted,
      Node,
      Piece,
      Rendered,
      decorate,
      mount,
      toast,
   },
};
use sunbird_sdk::{
   Decoration,
   Event as GatewayEvent,
   FromJson,
   Slot,
   Tag,
};

const GOOGLE_KEY: &str = "AIzaSyDLEeFI5OtFBwYBIoK_jj5m32rZK5CkCXA";
const TRANSLATE_URL: &str = "https://translate-pa.googleapis.com/v1/translate";
const LANGUAGES_URL: &str = "https://translate-pa.googleapis.com/v1/supportedLanguages";
const CHANNELS_KEY: &str = "channels";
const TEXT_CACHE_MAX: usize = 500;
const NOTES_MAX: usize = 500;
const MAX_ATTEMPTS: u8 = 3;
const RETRY_DELAYS_MS: [u64; 2] = [5_000, 60_000];
const PROTECTED_TOKEN_RE: &str = r#"```[\s\S]*?```|``[\s\S]*?``|`[^`\n]+`|https?:\/\/\S+|<a?:\w+:\d+>|<[@#][!&]?\d+>|<\/[\w -]+:\d+>|<t:-?\d+(?::[tTdDfFR])?>|@(?:everyone|here)"#;
const MARKERS: [char; 10] = ['⟦', '【', '〔', '〖', '«', '‹', '§', '¤', '¦', '¬'];
const TRANSLATE_ICON: &str = r#"<svg viewBox="0 96 960 960"><path fill="currentColor" d="m475 976 181-480h82l186 480h-87l-41-126H604l-47 126h-82Zm151-196h142l-70-194h-2l-70 194Zm-466 76-55-55 204-204q-38-44-67.5-88.5T190 416h87q17 33 37.5 62.5T361 539q45-47 75-97.5T487 336H40v-80h280v-80h80v80h280v80H567q-22 69-58.5 135.5T419 598l98 99-30 81-127-122-200 200Z"/></svg>"#;

#[derive(Clone, Copy, PartialEq, Eq, Tag)]
enum Hook {
   Translate,
   Channel,
   Gateway,
}

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "myLanguage",
      title = "Your language",
      description = "Language incoming messages are translated into, like en or it",
      default = "en"
   )]
   my_language:       String,
   #[setting(
      key = "translateBots",
      title = "Translate bots",
      description = "Also translate messages authored by bots",
      default = false
   )]
   translate_bots:    bool,
   #[setting(
      key = "translateHistory",
      title = "Translate history",
      description = "Also translate older messages when scrolling back",
      default = true
   )]
   translate_history: bool,
}

#[derive(FromJson)]
struct GoogleResponse {
   translation:     String,
   #[json(rename = "sourceLanguage")]
   source_language: String,
}

#[derive(FromJson)]
struct SupportedLanguages {
   #[json(rename = "sourceLanguages", default)]
   source_languages: Vec<SourceLanguage>,
}

#[derive(FromJson)]
struct SourceLanguage {
   language: String,
   name:     String,
}

#[derive(Clone)]
struct Translation {
   text:   String,
   source: String,
}

enum Note {
   Ready { text: String, source: String },
   Failed { attempts: u8, retry_at: u64 },
   Skip,
}

// Kept for the plugin's lifetime so the mounted UI and gateway subscriptions
// stay registered.
thread_local! {
   static NOTES: RefCell<HashMap<u64, Note>> = RefCell::new(HashMap::new());
   static EDITS: RefCell<HashMap<u64, u64>> = RefCell::new(HashMap::new());
   static EDIT_SEQ: Cell<u64> = const { Cell::new(0) };
   static PENDING: RefCell<HashSet<u64>> = RefCell::new(HashSet::new());
   static DECORATOR: RefCell<Option<Decorator>> = const { RefCell::new(None) };
   static BUTTON: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
   static SUBSCRIPTIONS: RefCell<Vec<Subscription>> = const { RefCell::new(Vec::new()) };
   static LANGUAGE_NAMES: RefCell<Option<HashMap<String, String>>> = const { RefCell::new(None) };
   static TEXT_CACHE: RefCell<HashMap<String, Translation>> = RefCell::new(HashMap::new());
   static QUEUE: RefCell<VecDeque<u64>> = const { RefCell::new(VecDeque::new()) };
   static WORKER: Cell<bool> = const { Cell::new(false) };
   static GENERATION: Cell<u64> = const { Cell::new(0) };
}

fn url_encode(value: &str) -> String {
   let mut out = String::with_capacity(value.len());
   for byte in value.as_bytes() {
      match *byte {
         b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
            out.push(*byte as char);
         },
         _ => out.push_str(&format!("%{byte:02X}")),
      }
   }
   out
}

fn snowflake_time(id: u64) -> u64 {
   (id >> 22) + 1_420_070_400_000
}

fn same_language(a: &str, b: &str) -> bool {
   let left = a.to_ascii_lowercase();
   let right = b.to_ascii_lowercase();
   if left == right {
      return true;
   }
   let left_base = left.split('-').next().unwrap_or(&left);
   let right_base = right.split('-').next().unwrap_or(&right);
   left_base == right_base && left_base != "zh"
}

struct Masked {
   text:   String,
   tokens: Vec<String>,
   marker: char,
}

fn marker_for(text: &str) -> char {
   MARKERS
      .into_iter()
      .find(|marker| !text.contains(*marker))
      .unwrap_or_else(|| {
         ('\u{E000}'..='\u{F8FF}')
            .find(|marker| !text.contains(*marker))
            .unwrap_or('\u{E000}')
      })
}

fn protect(text: &str) -> Option<Masked> {
   let pattern = Pattern::parse(PROTECTED_TOKEN_RE, PatternFlags::GLOBAL).ok()?;
   let found = pattern.find(text);
   let marker = marker_for(text);
   let mut tokens = Vec::new();
   let mut masked = String::with_capacity(text.len());
   let mut last = 0;

   for item in found {
      let start = item.whole.start as usize;
      let end = item.whole.end as usize;
      masked.push_str(&text[last..start]);
      masked.push_str(&format!("{marker}{}{marker}", tokens.len()));
      tokens.push(text[start..end].to_owned());
      last = end;
   }
   masked.push_str(&text[last..]);

   if !masked.chars().any(char::is_alphabetic) {
      return None;
   }
   Some(Masked {
      text: masked,
      tokens,
      marker,
   })
}

fn restore(text: &str, tokens: &[String], marker: char) -> String {
   let mut used = HashSet::new();
   let mut out = String::with_capacity(text.len());
   let mut rest = text;

   while let Some(start) = rest.find(marker) {
      out.push_str(&rest[..start]);
      let after = &rest[start + marker.len_utf8()..];
      let Some(end) = after.find(marker) else {
         out.push_str(&rest[start..]);
         return out;
      };
      let digits = after[..end].trim();
      match digits.parse::<usize>() {
         Ok(index) => {
            used.insert(index);
            match tokens.get(index) {
               Some(token) => out.push_str(token),
               None => {
                  out.push(marker);
                  out.push_str(&after[..end]);
                  out.push(marker);
               },
            }
         },
         Err(_) => {
            out.push(marker);
            out.push_str(&after[..end]);
            out.push(marker);
         },
      }
      rest = &after[end + marker.len_utf8()..];
   }
   out.push_str(rest);

   let lost = tokens
      .iter()
      .enumerate()
      .filter(|(index, _)| !used.contains(index))
      .map(|(_, token)| token.as_str())
      .collect::<Vec<_>>();
   if !lost.is_empty() {
      if !out.ends_with('\n') {
         out.push(' ');
      }
      out.push_str(&lost.join(" "));
   }
   out
}

async fn google(text: &str, target: &str) -> Result<Translation, String> {
   let cache_key = format!("{target}\0{text}");
   if let Some(cached) = TEXT_CACHE.with_borrow(|cache| cache.get(&cache_key).cloned()) {
      return Ok(cached);
   }

   let query = [
      ("params.client", "gtx"),
      ("dataTypes", "TRANSLATION"),
      ("key", GOOGLE_KEY),
      ("query.sourceLanguage", "auto"),
      ("query.targetLanguage", target),
      ("query.text", text),
   ]
   .iter()
   .map(|(name, value)| format!("{name}={}", url_encode(value)))
   .collect::<Vec<_>>()
   .join("&");

   let response = fetch(HttpRequest {
      method:  HttpMethod::Get,
      url:     format!("{TRANSLATE_URL}?{query}"),
      headers: Vec::new(),
      body:    None,
   })
   .await?;
   if response.status != 200 {
      return Err(format!("Google answered {}", response.status));
   }

   let body = String::from_utf8_lossy(&response.body);
   let Some(parsed) = GoogleResponse::parse(&body) else {
      return Err("Google answered something that is not JSON".to_owned());
   };
   let translation = Translation {
      text:   parsed.translation,
      source: parsed.source_language,
   };
   TEXT_CACHE.with_borrow_mut(|cache| {
      if cache.len() >= TEXT_CACHE_MAX
         && !cache.contains_key(&cache_key)
         && let Some(oldest) = cache.keys().next().cloned()
      {
         cache.remove(&oldest);
      }
      cache.insert(cache_key, translation.clone());
   });
   Ok(translation)
}

async fn language_names() -> HashMap<String, String> {
   if let Some(names) = LANGUAGE_NAMES.with_borrow(|names| names.clone()) {
      return names;
   }

   let response = match fetch(HttpRequest {
      method:  HttpMethod::Get,
      url:     format!("{LANGUAGES_URL}?client=gtx&display_language=en&key={GOOGLE_KEY}"),
      headers: Vec::new(),
      body:    None,
   })
   .await
   {
      Ok(response) => response,
      Err(err) => {
         write(Level::Warn, &format!("loading language names: {err}"));
         return HashMap::new();
      },
   };
   if response.status != 200 {
      write(
         Level::Warn,
         &format!(
            "loading language names: Google answered {}",
            response.status
         ),
      );
      return HashMap::new();
   }

   let body = String::from_utf8_lossy(&response.body);
   let Some(parsed) = SupportedLanguages::parse(&body) else {
      write(
         Level::Warn,
         "loading language names: Google answered something that is not JSON",
      );
      return HashMap::new();
   };
   let names = parsed
      .source_languages
      .into_iter()
      .map(|entry| (entry.language, entry.name))
      .collect::<HashMap<_, _>>();
   LANGUAGE_NAMES.set(Some(names.clone()));
   names
}

async fn language_name(code: &str) -> String {
   if code.is_empty() {
      return String::new();
   }
   language_names()
      .await
      .get(code)
      .cloned()
      .unwrap_or_else(|| code.to_ascii_uppercase())
}

fn enabled_channels() -> HashMap<u64, u64> {
   storage::get(CHANNELS_KEY)
      .and_then(|text| Value::parse(&text))
      .map(|value| {
         value
            .entries()
            .into_iter()
            .filter_map(|(channel, since)| Some((channel.parse().ok()?, since.unsigned()?)))
            .collect()
      })
      .unwrap_or_default()
}

fn save_channels(channels: &HashMap<u64, u64>) -> Result<(), String> {
   let entries = channels
      .iter()
      .map(|(channel, since)| format!("\"{channel}\":{since}"))
      .collect::<Vec<_>>()
      .join(",");
   storage::set(CHANNELS_KEY, &format!("{{{entries}}}")).map_err(|err| format!("{err:?}"))
}

fn reset() {
   GENERATION.set(GENERATION.get() + 1);
   NOTES.with_borrow_mut(HashMap::clear);
   EDITS.with_borrow_mut(HashMap::clear);
   PENDING.with_borrow_mut(HashSet::clear);
   QUEUE.with_borrow_mut(VecDeque::clear);
   TEXT_CACHE.with_borrow_mut(HashMap::clear);
   DECORATOR.with_borrow(|decorator| {
      if let Some(decorator) = decorator {
         decorator.invalidate(None);
      }
   });
}

fn toggle_channel(channel: u64) {
   let mut channels = enabled_channels();
   let enabled = channels.remove(&channel).is_some();
   if !enabled {
      channels.insert(channel, now());
   }
   if let Err(err) = save_channels(&channels) {
      write(Level::Warn, &format!("saving channels: {err}"));
      toast("Could not save the channel setting");
      return;
   }
   toast(if enabled {
      "Translation disabled for this channel"
   } else {
      "Translation enabled for this channel"
   });
   reset();
}

fn revision_of(id: u64) -> u64 {
   EDITS.with_borrow(|edits| edits.get(&id).copied().unwrap_or(0))
}

fn cache_note(id: u64, note: Note) {
   NOTES.with_borrow_mut(|notes| {
      if notes.len() >= NOTES_MAX
         && !notes.contains_key(&id)
         && let Some(oldest) = notes.keys().next().copied()
      {
         notes.remove(&oldest);
      }
      notes.insert(id, note);
   });
}

fn rendered(text: &str, source: &str) -> Rendered {
   let mut pieces = vec![Piece {
      text:  text.to_owned(),
      color: None,
      icons: Vec::new(),
   }];
   if !source.is_empty() {
      pieces.push(Piece {
         text:  format!("  ·  {source}"),
         color: Some(0x94_9B_A4),
         icons: Vec::new(),
      });
   }
   Rendered { pieces, tint: None }
}

async fn translate_note(id: u64) -> Note {
   // The decoration only carries an id, so the message is read back from the
   // cache.
   let Some(message) = find_message(id).await else {
      return Note::Skip;
   };
   let Some(channel) = message.channel() else {
      return Note::Skip;
   };
   let channels = enabled_channels();
   let Some(since) = channels.get(&channel) else {
      return Note::Skip;
   };
   let options = Options::load();
   let Some(author) = message.author() else {
      return Note::Skip;
   };
   let Some(content) = message.content() else {
      return Note::Skip;
   };
   if content.trim().is_empty() {
      return Note::Skip;
   }
   if author.id() == current_user() {
      return Note::Skip;
   }
   if author.bot() && !options.translate_bots {
      return Note::Skip;
   }
   if !options.translate_history && snowflake_time(id) < *since {
      return Note::Skip;
   }

   let target = options.my_language.trim();
   if target.is_empty() {
      return Note::Skip;
   }
   let Some(masked) = protect(&content) else {
      return Note::Skip;
   };

   let translation = match google(&masked.text, target).await {
      Ok(translation) => translation,
      Err(err) => {
         write(Level::Warn, &format!("translating {id}: {err}"));
         return Note::Failed {
            attempts: 0,
            retry_at: 0,
         };
      },
   };
   let text = restore(&translation.text, &masked.tokens, masked.marker);
   if text.trim().is_empty() || same_language(&translation.source, target) || text == content {
      return Note::Skip;
   }

   Note::Ready {
      source: language_name(&translation.source).await,
      text,
   }
}

struct LiveTranslator;

#[sunbird_sdk::plugin(
   tags: Hook,
   settings: Options,
   grants: [gateway, http],
   description: "Translates incoming messages in the channels you choose into your language, keeping mentions, links, emoji and code intact",
   version: "1.0.3",
   author: "Andrew-dll",
   enabled: false,
)]
impl Plugin for LiveTranslator {
   async fn init() -> Result<(), String> {
      let decorator = match decorate(
         Hook::Translate.into(),
         Decoration::MessageContentMarkup.name(),
         0,
      ) {
         Ok(decorator) => decorator,
         Err(_) => decorate(Hook::Translate.into(), Decoration::MessageContent.name(), 0)?,
      };
      DECORATOR.set(Some(decorator));

      let node = Node::create(
         Hook::Channel.into(),
         &Component::Button(Button {
            label:    "Translate channel".to_owned(),
            icon:     Some(Icon::Svg(TRANSLATE_ICON.to_owned())),
            style:    ButtonStyle::Icon,
            active:   false,
            disabled: false,
         }),
      )
      .map_err(|err| err.name().to_owned())?;
      let mounted =
         mount(Slot::ComposerActions.name(), &node).map_err(|err| err.name().to_owned())?;
      BUTTON.set(Some((node, mounted)));

      let update = subscribe(
         Hook::Gateway.into(),
         GatewayEvent::MessageUpdate.name(),
         Filter {
            channel: None,
            guild:   None,
            author:  None,
         },
      )?;
      let delete = subscribe(
         Hook::Gateway.into(),
         GatewayEvent::MessageDelete.name(),
         Filter {
            channel: None,
            guild:   None,
            author:  None,
         },
      )?;
      SUBSCRIPTIONS.set(vec![update, delete]);
      Ok(())
   }

   fn render(tag: Hook, id: u64) -> Option<Rendered> {
      if tag != Hook::Translate {
         return None;
      }

      // The host asks for every drawn message, so history translates lazily as
      // it scrolls into view.
      NOTES.with_borrow(|notes| {
         match notes.get(&id) {
            Some(Note::Ready { text, source }) => Some(rendered(text, source)),
            Some(Note::Skip) => None,
            Some(Note::Failed { retry_at, .. }) => {
               if now() >= *retry_at && PENDING.with_borrow_mut(|pending| pending.insert(id)) {
                  defer(Hook::Translate.into(), id);
               }
               None
            },
            None => {
               if PENDING.with_borrow_mut(|pending| pending.insert(id)) {
                  defer(Hook::Translate.into(), id);
               }
               None
            },
         }
      })
   }

   async fn deferred(tag: Hook, id: u64) {
      if tag != Hook::Translate {
         return;
      }
      QUEUE.with_borrow_mut(|queue| queue.push_back(id));
      // One worker keeps translations sequential and avoids a burst of
      // requests.
      if WORKER.replace(true) {
         return;
      }

      loop {
         let next = QUEUE.with_borrow_mut(VecDeque::pop_front);
         let Some(id) = next else {
            break;
         };
         let due = NOTES.with_borrow(|notes| {
            match notes.get(&id) {
               Some(Note::Ready { .. } | Note::Skip) => false,
               Some(Note::Failed { retry_at, .. }) => now() >= *retry_at,
               None => true,
            }
         });
         if !due {
            PENDING.with_borrow_mut(|pending| pending.remove(&id));
            continue;
         }
         let generation = GENERATION.get();
         let revision = revision_of(id);
         let note = translate_note(id).await;
         if generation != GENERATION.get() {
            continue;
         }
         if revision != revision_of(id) {
            QUEUE.with_borrow_mut(|queue| queue.push_back(id));
            continue;
         }
         let note = match note {
            Note::Failed { .. } => {
               let attempts = NOTES.with_borrow(|notes| {
                  match notes.get(&id) {
                     Some(Note::Failed { attempts, .. }) => attempts.saturating_add(1),
                     _ => 1,
                  }
               });
               Note::Failed {
                  attempts,
                  retry_at: if attempts >= MAX_ATTEMPTS {
                     u64::MAX
                  } else {
                     now() + RETRY_DELAYS_MS[usize::from(attempts - 1)]
                  },
               }
            },
            note => note,
         };
         cache_note(id, note);
         EDITS.with_borrow_mut(|edits| {
            edits.remove(&id);
         });
         PENDING.with_borrow_mut(|pending| pending.remove(&id));
         DECORATOR.with_borrow(|decorator| {
            if let Some(decorator) = decorator {
               decorator.invalidate(Some(id));
            }
         });
      }
      WORKER.set(false);
   }

   async fn gateway_event(tag: Hook, payload: &Payload) {
      if tag != Hook::Gateway {
         return;
      }
      let Some(id) = payload.id() else {
         return;
      };
      match payload.event().as_str() {
         event if event == GatewayEvent::MessageUpdate.name() => {
            if payload.content().is_some() {
               if PENDING.with_borrow(|pending| pending.contains(&id)) {
                  EDIT_SEQ.set(EDIT_SEQ.get() + 1);
                  let revision = EDIT_SEQ.get();
                  EDITS.with_borrow_mut(|edits| {
                     edits.insert(id, revision);
                  });
               } else {
                  EDITS.with_borrow_mut(|edits| {
                     edits.remove(&id);
                  });
               }
               NOTES.with_borrow_mut(|notes| notes.remove(&id));
               DECORATOR.with_borrow(|decorator| {
                  if let Some(decorator) = decorator {
                     decorator.invalidate(Some(id));
                  }
               });
            }
         },
         event if event == GatewayEvent::MessageDelete.name() => {
            NOTES.with_borrow_mut(|notes| notes.remove(&id));
            EDITS.with_borrow_mut(|edits| {
               edits.remove(&id);
            });
         },
         _ => {},
      }
   }

   async fn ui_event(tag: Hook, event: Event, place: Place) {
      if tag != Hook::Channel || !matches!(event, Event::Press) {
         return;
      }
      if let Some(channel) = place.channel {
         toggle_channel(channel);
      }
   }

   async fn setting_changed(_key: OptionsKey, _options: Options) {
      reset();
   }
}
