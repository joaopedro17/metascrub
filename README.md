# MetaScrub

> Remove hidden metadata from your files.

MetaScrub is a desktop app and command-line tool for Windows, macOS and Linux that inspects and removes hidden metadata (location, device, author, dates, download sources) from files and folders, so you can share them without leaking personal information.

**Status:** early development. `inspect`, `clean` and `verify` work for JPEG, PNG, WebP, GIF, BMP, TIFF, HEIC and AVIF images, DNG raw photos, MP4, QuickTime, Matroska (MKV) and WebM videos, M4A, MP3, FLAC, Ogg Vorbis, Opus and WAV audio, Word, Excel, PowerPoint, OpenDocument (LibreOffice) and PDF documents, EPUB e-books, ZIP, TAR and `.tar.gz` archives, and whole folders (`-r`).

## Install

### Desktop app

Download the installer for your system from the [releases page](https://github.com/joaopedro17/metascrub/releases):

| System | File |
|---|---|
| Windows 10 and 11 | `MetaScrub-v2.0.0-windows-x64-setup.exe` (`arm64` for ARM PCs) |
| macOS 10.13 and later | `MetaScrub-v2.0.0-macos-universal.dmg` (Intel and Apple silicon) |
| Debian, Ubuntu | `MetaScrub-v2.0.0-linux-x64.deb` (`arm64` for ARM) |
| Fedora, openSUSE | `MetaScrub-v2.0.0-linux-x64.rpm` (`arm64` for ARM) |

- **Windows:** the installer needs no administrator rights. After installing, it offers to add the `metascrub` command, so you can also use it from a terminal; it's off unless you tick it, and uninstalling removes it again. The `-portable.exe` runs without installing anything; it needs WebView2, which Windows 10 and 11 already have.
- **macOS:** open the `.dmg` and drag MetaScrub to Applications.
- **Linux:** `sudo apt install ./MetaScrub-v2.0.0-linux-x64.deb` or `sudo dnf install ./MetaScrub-v2.0.0-linux-x64.rpm`, which also installs WebKitGTK if it's missing. MetaScrub then appears among your apps; from a terminal it's `metascrub-gui`.

The app is in English or Brazilian Portuguese, following your system's language. Like the command, it works entirely on your computer: it never connects to the internet.

The installers aren't signed with an Apple or Microsoft certificate yet, so the first start needs one extra step:

- **macOS:** the first time, macOS says it can't check MetaScrub for malicious software. Open System Settings → Privacy & Security, scroll down to the message about MetaScrub and choose *Open Anyway*. (Right-click → *Open* no longer does this on recent macOS.)
- **Windows:** SmartScreen may say "Windows protected your PC". Choose *More info* → *Run anyway*.

### Command line

With [Rust](https://rustup.rs) installed, on any system:

```bash
cargo install metascrub --locked
```

This builds it from source. Or download a ready-made build, below. (On Windows, the app's installer can add the command too.)

### Download

Download the archive for your system from the [releases page](https://github.com/joaopedro17/metascrub/releases), extract it and put `metascrub` (`metascrub.exe` on Windows) somewhere on your `PATH`. Each release lists SHA-256 checksums in `SHA256SUMS`.

To check that a download (an archive or an installer) was built by this project's GitHub workflow from its source, and not changed since, use the [GitHub CLI](https://cli.github.com):

```bash
gh attestation verify metascrub-v2.0.0-x86_64-unknown-linux-musl.tar.gz --repo joaopedro17/metascrub
```

Next to each archive and installer, `.cdx.json` is its software bill of materials: every library in that binary, in [CycloneDX](https://cyclonedx.org) format. The app also has `-frontend.cdx.json`, for the JavaScript packages in its window. They're attested too (add `--predicate-type https://cyclonedx.org/bom` to check them). The licenses of everything built in are in `THIRD-PARTY-LICENSES.md`, inside each archive and installer.

The binaries aren't signed with an Apple or Microsoft certificate, so the first run needs one extra step:

- **macOS:** `xattr -d com.apple.quarantine metascrub`, or allow it in System Settings → Privacy & Security.
- **Windows:** SmartScreen may warn about an unknown publisher; choose *More info* → *Run anyway*.

### Code signing policy

Windows releases will be signed once the project's application to [SignPath Foundation](https://signpath.org) is approved.

- Committers and reviewers: [joaopedro17](https://github.com/joaopedro17)
- Approver: [joaopedro17](https://github.com/joaopedro17)

Only files built by this repository's GitHub workflow from its tagged source will be signed, and each release is approved by hand. MetaScrub doesn't send any information to other networked systems unless specifically requested by the user or the person installing or operating it.

### Tab completion and manual pages

The archives include completion scripts for Bash, Zsh, Fish and PowerShell in `completions/`, and manual pages in `man/`. `metascrub completions <shell>` and `metascrub man [command]` print the same files, so they also work when MetaScrub was installed another way. To install them:

| Shell | Command |
|---|---|
| Bash | `metascrub completions bash > ~/.local/share/bash-completion/completions/metascrub` |
| Zsh | `metascrub completions zsh > ~/.zfunc/_metascrub`, with `fpath+=~/.zfunc` before `compinit` in `~/.zshrc` |
| Fish | `metascrub completions fish > ~/.config/fish/completions/metascrub.fish` |
| PowerShell | Add `metascrub completions powershell \| Out-String \| Invoke-Expression` to your profile (`notepad $PROFILE`) |

For the manual pages on Linux or macOS, copy `man/*.1` into `~/.local/share/man/man1/` (or `/usr/local/share/man/man1/`); then `man metascrub` and `man metascrub-clean` work.

## Usage

```bash
metascrub inspect photo.jpg            # list hidden metadata, change nothing
metascrub clean photo.jpg              # write photo.clean.jpg next to it
metascrub clean -r photos -o shared    # clean a folder into shared/photos/…
metascrub clean --in-place photo.jpg   # replace the original
metascrub clean holiday.zip            # every file inside cleaned, in holiday.clean.zip
metascrub clean --dry-run -r photos    # show what would be removed
metascrub verify -r shared             # check nothing removable is left
metascrub clean --accept-changes report.docx   # accept tracked changes, then clean
metascrub clean -r --in-place --remove-junk --rename photos   # also tidy names and junk
metascrub clean --checksums photo.jpg  # also show the SHA-256 of the original and the copy
```

Originals are never changed unless you use `--in-place`. Existing files are never overwritten: a second output becomes `photo.clean-2.jpg`. Folders need `-r`; symbolic links aren't followed, and files that look already cleaned (`*.clean.*`) are skipped. With `-o`, files MetaScrub can't read are copied too, so the folder is complete, and reported as not cleaned.

Before a cleaned file is kept, MetaScrub reads it back the way `verify` does. If anything it should have removed is still there, the file isn't written (or the original isn't replaced) and it's reported as failed: that would be a bug in MetaScrub, worth [reporting](https://github.com/joaopedro17/metascrub/issues).

Reports hide metadata values so they're safe to share; `--show-values` shows them. `--json` prints machine-readable output, `-v` shows where in the file each finding is, and `-q` prints only problems and the summary. `--checksums` adds the SHA-256 of each file read and each file written, so you can show exactly which file you shared.

Reports are in English or Brazilian Portuguese, following your system's language (on Windows, the display language); other languages get English. To choose, set `METASCRUB_LANG` to `en` or `pt-BR`. `--json`, `--help`, the manual pages and the diagnostic log are always in English.

### What is removed and what is kept

| Format | Removed | Kept |
|---|---|---|
| JPEG | EXIF (GPS, camera, serial numbers, dates, names), thumbnails, XMP, IPTC and Photoshop data, comments, MPF secondary images, data after the image (such as Motion Photo videos), unknown segments | Image data, JFIF and Adobe color information, the HDR gain map of Ultra HDR photos (see below) |
| PNG | Text chunks, EXIF, XMP, timestamps, unknown chunks, data after the image | Image data, transparency, gamma and color chunks, HDR chunks, APNG animation |
| WebP | EXIF, XMP, unknown chunks, data after the image | Image data, transparency, animation |
| GIF | Comments, XMP, programs' own extensions, data after the image | Image data, animation (looping and frame timing) |
| BMP | A linked color profile (a file path), unused bytes (reserved fields, gaps before the pixels, data after them) | Image data and the header; an embedded color profile follows the rule below |
| TIFF | On every page: EXIF, GPS, XMP, IPTC and Photoshop data, names, dates, device and software names, document names (often a file path), Photoshop layers, map placement (GeoTIFF), unknown tags, unused bytes, data after the end | Image data (it never moves), the tags pictures need, page numbers |
| DNG | The same as TIFF, plus camera and lens serial numbers, the original file name, an embedded copy of the original raw file, maker notes, and the app and date of the preview | Raw data, previews, and what raw editors need: color matrices, levels, crops, the camera model's name (see below) |
| PDF | Document information (author, title, dates, software), XMP, the document ID (replaced by one computed from the cleaned file), page thumbnails, application data, comments, attachments, earlier versions left by incremental saves, unused objects, data after the end | Pages and their content; photos inside are cleaned like JPEG |
| Word, Excel, PowerPoint | Document properties (author, company, dates, custom properties), thumbnail, revision and document IDs, template and folder paths, printer settings, people lists, sensitivity labels, comments, unknown parts, ZIP dates | The document's content; images inside are cleaned like the formats above |
| OpenDocument (ODT, ODS, ODP, ODG) | Document properties (`meta.xml`: author, dates, editing time, template path, custom properties), thumbnail, view and printer settings, editing-session IDs, file paths in settings, comments, files not in the manifest, ZIP dates | The document's content and layout settings; images inside are cleaned like the formats above |
| EPUB | Author, contributors, publisher, dates, descriptions, other identifiers, calibre and Apple Books extras, program names and `<meta>` tags in pages, files not in the package, ZIP dates. The book's identifier is replaced by one computed from the cleaned book | Title, language, the cover, layout and accessibility settings, the content; images inside are cleaned like the formats above |
| HEIC, AVIF | EXIF (rebuilt with only the orientation), XMP, data after the image | Image data, previews, depth and HDR gain maps (see below) |
| MKV, WebM | Title, date, tags (names, comments, locations, encoder names), track names, chapter titles (blanked; the chapters stay), the muxing and writing app (blanked), file names and IDs of the recording, attachments other than fonts (cover art, other files), data after the end | Picture, sound and subtitles; fonts that styled subtitles need |
| MP4, MOV, M4A | Location, device make and model, software and encoder names, titles, names, comments, cover art and other tags (QuickTime user data, Apple and iTunes metadata, XMP), dates in the headers (set to zero), timecodes and GPS or sensor tracks (zeroed), leftover data in free space, data after the end | Picture and sound |
| MP3 | ID3v2 and ID3v1 tags (title, artist, album, dates, comments, lyrics, cover art, loudness levels and every other tag), APE and Lyrics3 tags | The sound, byte for byte, and the first frame that holds the length and seek table (with the encoder's name) |
| FLAC | Vorbis comments (title, artist, dates, comments, loudness levels and every other tag, and the encoder's name), pictures, application data, padding, ID3 and APE tags added before or after | The sound, byte for byte, the stream description, seek table and cue sheet |
| Ogg Vorbis, Opus | The comment header (title, artist, dates, comments, cover art, loudness levels and every other tag, and the encoder's name, left empty), ID3 and APE tags added after | The sound, byte for byte, the codec's other headers, and Opus's volume adjustment |
| WAV | Tags (`LIST INFO`), names and notes on cue points, Broadcast WAV metadata (description, originator, reference, dates, time of day, UMID, loudness, coding history), iXML, XMP, ID3, the sampler's maker and model and SMPTE time (set to zero), any other chunk, data after the end | The sound, byte for byte, its format, cue points, sampler loops and instrument settings |
| ZIP, TAR, gzip | Dates, owner names and IDs, permissions (reset to 644, or 755 for folders and programs), comments, extra fields and PAX records (including saved download addresses), gzip's original file name, junk files | Every file inside, cleaned like the formats above; files MetaScrub can't read are kept as they are |

**Ultra HDR photos** (from recent Android phones, and JPEGs with an ISO 21496-1 gain map from editors such as Lightroom) keep their gain map, the second image that brightens the photo on HDR screens. The gain map is cleaned like any JPEG and keeps only its HDR settings; the main image keeps only the HDR version and the list that says where the gain map is, rewritten for the cleaned file. A Motion Photo video is still removed. The gain map shows nothing the photo doesn't, so it's listed as low risk.

By default, two things that affect how the image looks are kept:

- **Rotation:** a rotated photo keeps a minimal EXIF with only the Orientation tag, so it doesn't display sideways. `--strip-orientation` removes it.
- **Color profile:** kept only if it's a standard one (sRGB, Display P3, Adobe RGB), which reveals nothing. Other profiles can identify a calibrated monitor and are removed; `--keep color-profile` keeps them.

### TIFF and DNG

Every page and every sub-image (such as a DNG's raw data and previews) is cleaned, and only the tags a picture needs are kept: anything MetaScrub doesn't know is removed. The picture data never moves; bytes no kept tag points to are zeroed.

- **DNG raw photos** keep the camera model's name (such as "Canon EOS R5"): raw editors need it to choose the camera's color profile, and the color numbers they also need reveal the model anyway. Serial numbers, the owner and the original file name go. Previews are kept and reported.
- **Photoshop layers** are removed. The flat picture stays exactly as it was, and Photoshop opens the file without layers.
- **Map placement** (GeoTIFF) says where a map or aerial picture lies on Earth, so it's removed like any location. `--keep location` keeps it for maps; photo GPS is removed either way.
- **Other camera raw formats** built on TIFF (Nikon NEF, Canon CR2, Sony ARW and others) are refused: their decoders need the maker notes that hold the serial numbers. So are TIFFs with old-style JPEG or uncommon compressions.

### Office documents

`.docx`, `.xlsx`, `.pptx` and their macro-enabled and template variants. Some things in a document are content you may want, so they get a choice or a warning instead of being removed silently:

- **Comments** are removed with their markers. `--keep comments` keeps them, with every author shown as "Author" and the dates removed (or reset to 1980 where PowerPoint requires one).
- **Tracked changes** in Word can hide deleted text, and every way of removing them changes the text, so a file with tracked changes isn't cleaned until you choose: `--accept-changes` keeps the text as it reads now, `--reject-changes` goes back to the text before the changes. Either way the history and the reviewers' names are removed.
- **Embedded documents** (such as the workbook behind a chart) are cleaned with the same rules. Other embedded files (OLE objects, PDFs) and **macros** are kept and reported, since MetaScrub can't look inside them.
- **Links to other workbooks** keep only the file name, not the folder it was in.
- **Hidden content** (hidden text, hidden sheets or slides, speaker notes) is reported but left alone: it's part of the document.

### OpenDocument files

`.odt`, `.ods`, `.odp`, `.odg` and their templates, as LibreOffice and OpenOffice write them. The same choices as for Office documents apply:

- **Comments** are removed. `--keep comments` keeps them, with every author shown as "Author" and the dates removed.
- **Settings** stay where the layout depends on them (documents converted from Word need them); how the document was last viewed, the printer and its driver data go.
- **Embedded objects** (charts) are cleaned with the same rules; pictures like the formats above. **Macros** (Basic, scripts) are kept and reported.
- **Hidden content** (hidden text, sheets and slides, speaker notes) is reported but left alone.
- **Tracked changes:** files with tracked changes are refused for now. Accept or reject them in LibreOffice first (Edit ▸ Track Changes ▸ Manage).
- **Signed** files are refused (cleaning would break the signature), and **password-protected** ones skipped.

### E-books

EPUB 2 and 3 books. The title and language always stay, since reading apps need them.

- **Author, publisher and ISBN** are removed by default: tools that make e-books often fill in the author from the computer's account. `--keep book-info` keeps them.
- **The book's identifier** is replaced by one computed from the cleaned book, so it reveals nothing, the same book always gets the same one, and different books get different ones (reading apps use it to keep books and reading positions apart).
- **Embedded fonts** that are scrambled (font obfuscation, which isn't DRM) are scrambled again with the new identifier, so they still work.
- **DRM-protected** books are refused, and so are books with several renditions (a fixed-layout and a reflowable version in one file).

### PDF documents

Every cleaned PDF is written anew from what the document still uses, so text from earlier versions saved at the end of the file can't survive.

- **Comments** (sticky notes, highlights, drawings, stamps) are removed. `--keep comments` keeps them, with every author shown as "Author" and the dates removed. Links and form fields are never touched.
- **Attachments** are removed. `--keep attachments` keeps them, cleaned with the same rules when MetaScrub can read them (a photo or Word document attached to a PDF), with only their file name and no dates.
- **Scripts** (JavaScript) and **filled-in form fields** are reported but left alone.
- **Encrypted** PDFs are skipped, since MetaScrub never asks for passwords. **Digitally signed** PDFs are refused: rewriting them would break the signature.

### Videos, music and HEIC photos

MP4, QuickTime (`.mov`), M4A and HEIC/AVIF files are cleaned in place: nothing is moved, so every video frame and image stays exactly where it was. Metadata blocks become empty space of the same size, dates and recorded data are set to zero, and the photo's EXIF and XMP are overwritten at their own size.

- **GPS and sensor tracks** that some cameras record next to the picture (GoPro, DJI, Google's camera motion track, Apple's timed metadata) are zeroed; the video still plays. Data tracks MetaScrub doesn't recognize are reported but left alone, and a video split into fragments with such a track is refused.
- **Subtitles and chapter titles** aren't checked: they're reported when a video has them.
- **Previews, depth maps and HDR gain maps** in HEIC and AVIF photos are kept: they show only what the photo shows, and removing them would break how the photo displays. They're listed as low risk.
- **Music** loses its tags too: title, artist, album and cover art are removed along with everything else.
- 3GP videos, camera raw files (`.cr3`) and other formats that share this structure aren't cleaned.

MKV and WebM files are cleaned the same way: metadata becomes empty space of the same size, and text the format requires (the app names, chapter titles) is blanked, so pictures and sound don't move. Recordings written without a final size, as browsers (screen and webcam recordings) and OBS write them, are cleaned too.

- **Attachments:** fonts stay, since styled subtitles need them to look right; cover art and any other attached file are removed.
- **Chapters** stay so you can still jump between them, but their titles are emptied.
- **Subtitles** aren't checked, as in MP4: they're reported when a video has them.

MP3, FLAC, Ogg and WAV files keep exactly their sound: only the tags are removed, so it plays exactly as before. In Ogg files the tags sit in a header every file needs, so it's replaced with an empty one; the pages of sound get new page numbers and checksums, but the sound in them isn't touched. MetaScrub checks that everything between the tags is sound (for FLAC and Ogg, through checksums); a file with other data among its frames or pages is refused, since that data could hold anything, and so is an MP3 with less than three frames of sound. Ogg files with more than one stream (several tracks in one file, or one after another) and Ogg files holding FLAC, Speex or video aren't cleaned. WAV files over 4 GB (RF64) and WAV files with object audio (ADM, as in Dolby Atmos masters) are refused.

### Archives

ZIP, TAR and gzip-compressed files (`.tar.gz`, `.tgz`, `.gz`) are treated like a folder inside a file: every file in them is cleaned with the same rules, and the result is a new archive. Archives inside archives are cleaned too, up to 3 levels deep.

- **Files MetaScrub can't read** (a text file, a damaged photo, an encrypted or too deeply nested archive) are kept exactly as they are and listed as possibly still containing hidden information.
- **Junk files** inside (`__MACOSX/`, `.DS_Store`, `._` files, `Thumbs.db`) are always removed: the cleaned archive is a new file, so nothing of yours is deleted.
- **Symbolic links** inside are kept, never followed, and listed with their target.
- **Safety:** an archive may unpack to at most 4 GB in total, archives inside it included, with at most 10,000 files, and no file may unpack to more than 100 times its compressed size (zip bombs). Archives with paths that point outside them (`../`) are refused; encrypted ones are skipped, since MetaScrub never asks for passwords. Archives of any size are processed a file at a time, using temporary files rather than memory for large ones.
- **Office, OpenDocument and EPUB files** inside archives are cleaned like files on disk. **Apps and extensions** are ZIP files too (`.jar`, `.apk`, `.vsix`, …), but they're often signed and depend on their exact content, so they're not treated as archives.

### Files and folders

Some information isn't inside a file at all, but stored next to it by the operating system or left in its folder:

- **Download addresses and tags.** Browsers record where a file was downloaded from: in extended attributes on Linux and macOS (`user.xdg.origin.url`, `com.apple.metadata:kMDItemWhereFroms`, `com.apple.quarantine`), and in the `Zone.Identifier` stream on Windows. Finder tags and comments live there too. MetaScrub reports them for files and folders. Its outputs are new files, so they never carry them; with `--in-place` they're removed, even from files MetaScrub can't read (whose content stays as it is).
- **Dates.** Output files and folders get the date 1980-01-01, and keep the original's permissions. With `--in-place -r`, so do the cleaned folder and the folders in it; with `-o`, the folders created in the output (not the output folder itself). `--keep file-times` leaves the current date instead. Cleaning next to the originals leaves folders alone.
- **Junk files** that the operating system leaves in folders (`.DS_Store`, `Thumbs.db`, `desktop.ini`, `._` files, `__MACOSX` folders) can hold thumbnails, file names and download addresses. They're reported; `--remove-junk` deletes them with `--in-place`, or leaves them out of the `-o` copy.
- **File names** like `IMG_20261102_143512.jpg`, `PXL_…`, `Screenshot 2026-11-02 …` or `WhatsApp Image …` show when a file was made and on which phone or with which app. They're reported; `--rename` gives such files a neutral name: `image-001.jpg`, `video-001.mp4`, `audio-001.m4a`, `document-001.pdf` or `file-001.zip`, numbered per folder. Names without a date or a known camera or app pattern stay as they are.

### Exit codes

| Code | Meaning |
|---|---|
| 0 | Success (skipped and copied files aren't failures) |
| 1 | Some files failed |
| 2 | Invalid usage |
| 3 | All files failed |
| 4 | `verify` found metadata that cleaning would remove |
| 130 | Stopped with Ctrl+C |

### Speed and memory

Measured with the Linux download of 1.1.1 on a 24-thread PC (WSL) with an SSD, three runs each:

| Task | Time | Peak memory |
|---|---|---|
| Inspect 5,100 small files of every supported type in 100 folders | 1.3 s | 20 MB |
| Clean the same folders | 2.1–2.2 s | 24 MB |
| Clean 200 phone photos (8 MB each, 1.6 GB) | 1.1–1.4 s | 34 MB |
| Clean a 2 GB video | 0.9–3 s | 2 MB |
| Clean a 600 MB ZIP of 75 phone photos | 16–20 s | 42 MB |
| Clean four 400 MB PDFs | 13–15 s | 2 GB |

The Linux download is built with musl so it runs on any distribution; musl handles memory more slowly when several files are processed at once. Built from source on Linux (`cargo install`), the small files and photos are up to eight times faster.

Videos, music and archives are processed from disk, so their size barely changes the memory used. Images, PDFs and Office files are read whole, and a PDF can take several times its size while it's rewritten; MetaScrub processes up to 4 files at once, but large ones wait their turn so they stay within about 2 GB together. A single file larger than that runs alone.

### Stability

From 1.0, MetaScrub follows [Semantic Versioning](https://semver.org). Within a major version (2.x), scripts that use it keep working:

- **Commands, options and exit codes** keep their names and meaning. New ones may be added.
- **The JSON report** (`--json`) keeps its fields, their meaning and `"schema_version": 1`. New fields and new values (formats, kinds of findings, outcomes, reasons) may be added in any release, so a script should ignore fields it doesn't know and treat values it doesn't know as "something else".
- **What is found** may grow: a later release may find, and remove, more than an earlier one, and may judge a finding's risk differently.
- **The text report** is written for people and may be reworded in any release. Scripts should use `--json` and the exit codes, not the text.

Anything else would need a new major version, with a new `schema_version` for JSON changes. 2.0 broke none of this: it added the desktop app, and scripts written for 1.x keep working. Before 1.0, anything could change. [CHANGELOG.md](CHANGELOG.md) lists what changed in each release.

### Reporting a problem

If MetaScrub fails on a file or does something unexpected, run the same command again with `--log metascrub.log` and attach that file to an [issue](https://github.com/joaopedro17/metascrub/issues):

```bash
metascrub clean -r photos -o shared --log metascrub.log
```

The log shows what MetaScrub did with each file: the format it found, each step and how long it took, and the full error. It **never contains metadata values**, and files are numbered (`file 12`) instead of named, so it's safe to share. With `--show-values` it names the files too; check it before you share it. An existing file is never overwritten: a second log becomes `metascrub-2.log`. Nothing is logged without `--log`. For debugging, `METASCRUB_LOG=debug` prints the same messages to the terminal.

## Limitations

MetaScrub removes **hidden metadata**. It does not:

- Remove what is visible or audible in the file itself: faces, reflections, street signs, landmarks, text in the image.
- Remove invisible watermarks or steganography, or defeat camera sensor fingerprinting.
- Guarantee anonymity.
- Securely delete originals. With `--in-place`, the original bytes may still be recoverable from the disk, and other hard links to the file keep the original.
- Clean files it can't read: they're copied or skipped, never silently passed off as clean. This version reads JPEG, PNG, WebP, GIF, BMP, TIFF, HEIC and AVIF images, DNG raw photos, MP4, MOV, MKV, WebM, M4A, MP3, FLAC, Ogg Vorbis, Opus and WAV files, Office, OpenDocument and PDF documents, EPUB e-books, and ZIP, TAR and gzip archives.
- Check subtitles, MP4 chapter titles or what's in the sound itself, or clean AVI or 3GP videos.
- Clean 7z or RAR archives, ZIP files compressed with methods other than Deflate (such as LZMA or Zstandard), or TAR archives with sparse files or device files. These are refused and reported.
- Clean encrypted or digitally signed PDFs. They're skipped or refused and reported.
- Clean old-format (`.doc`, `.xls`, `.ppt`) or password-protected Office files, Excel workbooks with change history (shared workbooks), or documents linked to files outside them (linked images or objects). These are skipped or refused and reported.
- Clean OpenDocument files with tracked changes, signed or password-protected ones, flat OpenDocument files (`.fodt`), e-books with DRM or several renditions. These are refused or skipped and reported.
- Remove what documents contain as content: text, hidden text, speaker notes, cached values from linked workbooks, form values, scripts, or what's inside macros and embedded files it can't read.
- Set every date the file system keeps. On Linux, a file's change time (ctime) and creation time can't be set by normal programs.
- Remove `com.apple.provenance` on macOS: the system adds it to files written by downloaded apps (MetaScrub included) and doesn't allow removing it. It's an ID, not a description of you or the file, so it isn't reported either.
- Rename folders, or files with names you chose yourself, even if they reveal something. Names of files inside archives are never changed.

## Development

Common tasks are in the [`justfile`](justfile). Install [just](https://github.com/casey/just) once:

```bash
cargo install just --locked
```

Then run `just` to list the commands. The main ones:

| Command | What it does |
|---|---|
| `just check` | Everything CI checks: formatting, lints, tests, dependency policy |
| `just test` | All tests (needs [exiftool](https://exiftool.org), as in CI; when installed, [LibreOffice](https://www.libreoffice.org) checks cleaned Office files still open, [qpdf](https://qpdf.sourceforge.io) and poppler's `pdftoppm` that cleaned PDFs are valid and render, and [ffmpeg](https://ffmpeg.org) and libheif's `heif-convert` that cleaned videos and photos still play and decode) |
| `just fmt` | Format the code |
| `just run inspect photo.jpg` | Run MetaScrub from the source |
| `just fixtures` | Regenerate the test fixtures and the expected test output (needs ffmpeg, and libheif's `heif-enc` with its x265 and aom plugins) |
| `just fuzz jpeg 600` | Fuzz a parser for 10 minutes (Linux/macOS, nightly Rust) |

The desktop app's commands need [Node.js](https://nodejs.org) and [pnpm](https://pnpm.io) (`npm install --global pnpm`), and on Linux WebKitGTK (`sudo apt install libwebkit2gtk-4.1-dev`):

| Command | What it does |
|---|---|
| `just gui` | Run the app, reloading the window when the frontend changes |
| `just gui-check` | The app's lints and tests, as in CI |
| `just gui-e2e` | Drive the real window end to end (needs [tauri-driver](https://crates.io/crates/tauri-driver)) |
| `just gui-bundle` | Build the installers for this system (needs [cargo-about](https://github.com/EmbarkStudios/cargo-about), `cargo install cargo-about --locked --features cli`) |
| `just gui-icons` | Redraw the app icons from `crates/metascrub-gui/icons/source` (Linux and macOS) |

`just check` also needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny --locked`).

## Support

MetaScrub is free and always will be. If it's kept something private for you
and you feel like saying thanks, you can [buy me a coffee](https://buymeacoffee.com/joaopedro.luz17)
— entirely optional, hugely appreciated.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
