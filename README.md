# LiveTranslator

Translates incoming messages in the channels you choose into your language for Sunbird.

This is the incoming-only port of the Vencord plugin. Sunbird draws the translation under the original message; it cannot replace message content in place. Outgoing translation is not included because Sunbird's send hook is synchronous.

The plugin needs a Sunbird build with the `stores.find-message` API. That API is not in the 0.8.1 stable release.

> **Update Sunbird to the prerelease beta channel before installing.** On desktop, open Settings, Sunbird, Updater, turn on **Prerelease Channel**, update and restart. On Android, set **Update channel** to Prerelease, then update. iOS stays on stable, so wait for the next stable release there.

This port comes from the Vencord plugin at [Andrew-dll/LiveTranslator](https://github.com/Andrew-dll/LiveTranslator).

## Screenshots

The translate button in the message box:

![Translate button next to the GIF and emoji buttons](docs/translate-button.png)

A translated message, with the translation under the original text:

![A French message with its Italian translation underneath](docs/translated-message.png)

## Build

Requirements: Rust nightly 2026-11-20 with `rust-src` and the `wasm32-unknown-unknown` target, plus binaryen's `wasm-opt` on `PATH`.

```sh
cargo install --locked --git https://github.com/sunbird-tools/sunbird --rev 635b57c973bbc1cc0122b0184b2c209019bac8d2 plugin-pack
plugin-pack live-translator/ --out dist
```

The component is written to `dist/live-translator.wasm`.

## Install

1. Build the plugin with `plugin-pack` or install the released `live-translator.wasm`.
2. In Sunbird, open Settings, Sunbird, Plugins, Install from file, and pick `live-translator.wasm`.
3. Enable **LiveTranslator**.
4. Set **Your language** to a code from the table below.
5. In a channel, press the translate button in the message box to enable translation for that channel. A toast confirms the change.

Each channel keeps its own switch. The switch is stored with the plugin, so it survives a restart.

## Settings

| Setting | Default | Description |
| --- | --- | --- |
| Your language | `en` | Language incoming messages are translated into |
| Translate bots | Off | Also translate messages authored by bots |
| Translate history | On | Also translate older messages when scrolling back |

## Supported languages

Use the code exactly as shown. The value is a Google Translate language code, not a country code. Examples:

- `it` = Italiano
- `en` = English
- `de` = Deutsch
- `fr` = Français
- `es` = Español
- `pt` = Português
- `ja` = 日本語
- `ko` = 한국어
- `zh-CN` = Cinese semplificato
- `zh-TW` = Cinese tradizionale

<details>
<summary>All 133 supported language codes</summary>

| Code | Lingua | English |
| --- | --- | --- |
| `af` | Afrikaans | Afrikaans |
| `ak` | Akan | Twi |
| `sq` | Albanese | Albanian |
| `am` | Amarico | Amharic |
| `ar` | Arabo | Arabic |
| `hy` | Armeno | Armenian |
| `as` | Assamese | Assamese |
| `ay` | Aymara | Aymara |
| `az` | Azerbaigiano | Azerbaijani |
| `bm` | Bambara | Bambara |
| `eu` | Basco | Basque |
| `bn` | Bengalese | Bengali |
| `bho` | Bhojpuri | Bhojpuri |
| `be` | Bielorusso | Belarusian |
| `my` | Birmano | Myanmar (Burmese) |
| `bs` | Bosniaco | Bosnian |
| `bg` | Bulgaro | Bulgarian |
| `ca` | Catalano | Catalan |
| `ceb` | Cebuano | Cebuano |
| `cs` | Ceco | Czech |
| `zh-CN` | Cinese (Cina) | Chinese (Simplified) |
| `zh-TW` | Cinese (Taiwan) | Chinese (Traditional) |
| `ko` | Coreano | Korean |
| `co` | Corso | Corsican |
| `ht` | Creolo haitiano | Haitian Creole |
| `hr` | Croato | Croatian |
| `ku` | Curdo | Kurdish (Kurmanji) |
| `ckb` | Curdo centrale | Kurdish (Sorani) |
| `da` | Danese | Danish |
| `dv` | Divehi | Dhivehi |
| `doi` | Dogri | Dogri |
| `iw` | Ebraico | Hebrew |
| `eo` | Esperanto | Esperanto |
| `et` | Estone | Estonian |
| `ee` | Ewe | Ewe |
| `tl` | Filippino | Filipino |
| `fi` | Finlandese | Finnish |
| `fr` | Francese | French |
| `fy` | Frisone occidentale | Frisian |
| `gd` | Gaelico scozzese | Scots Gaelic |
| `gl` | Galiziano | Galician |
| `cy` | Gallese | Welsh |
| `lg` | Ganda | Luganda |
| `ka` | Georgiano | Georgian |
| `ja` | Giapponese | Japanese |
| `jw` | Giavanese | Javanese |
| `el` | Greco | Greek |
| `gn` | Guaraní | Guarani |
| `gu` | Gujarati | Gujarati |
| `ha` | Hausa | Hausa |
| `haw` | Hawaiano | Hawaiian |
| `hi` | Hindi | Hindi |
| `hmn` | Hmong | Hmong |
| `ig` | Igbo | Igbo |
| `ilo` | Ilocano | Ilocano |
| `id` | Indonesiano | Indonesian |
| `en` | Inglese | English |
| `ga` | Irlandese | Irish |
| `is` | Islandese | Icelandic |
| `it` | Italiano | Italian |
| `kn` | Kannada | Kannada |
| `kk` | Kazako | Kazakh |
| `km` | Khmer | Khmer |
| `rw` | Kinyarwanda | Kinyarwanda |
| `ky` | Kirghiso | Kyrgyz |
| `gom` | Konkani | Konkani |
| `kri` | Kri | Krio |
| `lo` | Lao | Lao |
| `la` | Latino | Latin |
| `lv` | Lettone | Latvian |
| `ln` | Lingala | Lingala |
| `lt` | Lituano | Lithuanian |
| `lus` | Lushai | Mizo |
| `lb` | Lussemburghese | Luxembourgish |
| `mk` | Macedone | Macedonian |
| `mai` | Maithili | Maithili |
| `ml` | Malayalam | Malayalam |
| `ms` | Malese | Malay |
| `mg` | Malgascio | Malagasy |
| `mt` | Maltese | Maltese |
| `mni-Mtei` | Manipuri (meetei mayek) | Meiteilon (Manipuri) |
| `mi` | Maori | Maori |
| `mr` | Marathi | Marathi |
| `mn` | Mongolo | Mongolian |
| `ne` | Nepalese | Nepali |
| `no` | Norvegese | Norwegian |
| `ny` | Nyanja | Chichewa |
| `or` | Odia | Odia (Oriya) |
| `nl` | Olandese | Dutch |
| `om` | Oromo | Oromo |
| `ps` | Pashto | Pashto |
| `fa` | Persiano | Persian |
| `pl` | Polacco | Polish |
| `pt` | Portoghese | Portuguese |
| `pa` | Punjabi | Punjabi |
| `qu` | Quechua | Quechua |
| `ro` | Rumeno | Romanian |
| `ru` | Russo | Russian |
| `sm` | Samoano | Samoan |
| `sa` | Sanscrito | Sanskrit |
| `sr` | Serbo | Serbian |
| `sn` | Shona | Shona |
| `sd` | Sindhi | Sindhi |
| `si` | Singalese | Sinhala |
| `sk` | Slovacco | Slovak |
| `sl` | Sloveno | Slovenian |
| `so` | Somalo | Somali |
| `nso` | Sotho del nord | Sepedi |
| `st` | Sotho del sud | Sesotho |
| `es` | Spagnolo | Spanish |
| `su` | Sundanese | Sundanese |
| `sv` | Svedese | Swedish |
| `sw` | Swahili | Swahili |
| `tg` | Tagico | Tajik |
| `ta` | Tamil | Tamil |
| `tt` | Tataro | Tatar |
| `de` | Tedesco | German |
| `te` | Telugu | Telugu |
| `th` | Thailandese | Thai |
| `ti` | Tigrino | Tigrinya |
| `ts` | Tsonga | Tsonga |
| `tr` | Turco | Turkish |
| `tk` | Turcomanno | Turkmen |
| `uk` | Ucraino | Ukrainian |
| `ug` | Uiguro | Uyghur |
| `hu` | Ungherese | Hungarian |
| `ur` | Urdu | Urdu |
| `uz` | Uzbeco | Uzbek |
| `vi` | Vietnamita | Vietnamese |
| `xh` | Xhosa | Xhosa |
| `yi` | Yiddish | Yiddish |
| `yo` | Yoruba | Yoruba |
| `zu` | Zulu | Zulu |

</details>

## Behavior

- Translates messages in enabled channels into **Your language**.
- Skips your own messages.
- Skips bot messages unless **Translate bots** is on.
- Skips messages older than the moment the channel was enabled when **Translate history** is off.
- Keeps mentions, links, custom emoji, timestamps and code out of the translation request.
- Caches translations and translates one message at a time to avoid request bursts.

## Privacy

Message text is sent to Google Translate. Mentions, URLs, custom emoji, timestamps and code are replaced with placeholders before the request and restored afterward, but the remaining text leaves the client.

## Limitations

- Incoming messages only.
- The translation appears under the original message. Sunbird has no in-place message replacement.
- The channel switch is a per-channel toggle, not the Off, Send and Both modes from the Vencord plugin.
- The language is chosen by code. A menu is possible with a static Sunbird select, but a 133-entry dropdown is less practical than this table.

## License

GPL-3.0-or-later. Portions of the translation request logic are adapted from Vencord's Translate plugin, copyright Vendicated and contributors, GPL-3.0-or-later.
