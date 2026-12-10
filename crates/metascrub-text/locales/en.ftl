## Every sentence MetaScrub shows people. pt-BR.ftl must have the same
## messages; a test checks it.

## What was found

finding-gps-location = Location where it was created
finding-person-name = A person's name (author, artist or owner)
finding-device-serial = Serial number of the camera or device
finding-file-path = A file path from the computer that made it
finding-download-url = The web address it was downloaded from
finding-thumbnail = A small preview image (may show the original before cropping or edits)
finding-hidden-image = Extra hidden images (such as depth maps)
finding-trailing-data = Hidden data added after the file's content (such as a Motion Photo video)
finding-tracked-changes = Tracked changes (may contain deleted text)
finding-comment = A comment
finding-embedded-file = Another file embedded inside it
finding-macros = Macros or scripts (programs that can run when the file is opened)
finding-earlier-versions = Earlier versions of the document (may include removed text)
finding-unread-file = A file inside that MetaScrub can't read, kept as it is (it may still contain hidden information)
finding-symbolic-link = A shortcut (symbolic link) inside, kept and not followed
finding-form-data = Values typed into form fields
finding-text-track = Subtitles or chapter titles, which MetaScrub doesn't check
finding-hidden-content = Hidden content (hidden text, sheets or slides, or speaker notes)
finding-junk-file = A junk file left by the operating system (may hold thumbnails, file names or download addresses)
finding-description = A title, caption or keywords
finding-organization = A company or organization name
finding-custom-property = A custom property (extra details added by a program or person)
finding-file-attribute = Extra data the file system stores with the file
finding-device-model = Make and model of a device (camera, phone, printer)
finding-software = Software or app used
finding-timestamp = Date and time
finding-file-name = The file name (shows when it was made, or which phone or app made it)
finding-document-id = A unique ID that can link copies of this file
finding-unknown-metadata = Metadata MetaScrub doesn't recognize
finding-color-profile = Color profile
finding-orientation = Rotation setting
finding-cover-art = Cover picture (album or audiobook art)
finding-technical-info = Technical details (encoding, settings, statistics)
finding-extension-mismatch = The file name's extension doesn't match the real file type
finding-other = Other metadata

risk-high = High risk
risk-medium = Medium risk
risk-low = Low risk

## What happens to it. $tense is future (inspect, verify), conditional
## (clean --dry-run) or past (clean).

disposition-remove =
    { $tense ->
        [future] will be removed
        [conditional] would be removed
       *[past] removed
    }
disposition-reset =
    { $tense ->
        [future] will be reset to a neutral value
        [conditional] would be reset to a neutral value
       *[past] reset to a neutral value
    }
disposition-remove-or-reset =
    { $tense ->
        [future] will be removed or reset to a neutral value
        [conditional] would be removed or reset to a neutral value
       *[past] removed or reset to a neutral value
    }
disposition-junk-left = left alone: --remove-junk removes it
disposition-name-left = left alone: --rename replaces it
disposition-keep-to-render = kept: needed to display correctly
disposition-keep-standard-profile = kept: a standard profile that reveals nothing
disposition-keep-asked = kept: you asked to keep it
disposition-keep-not-written = kept: no copy of this file is written
disposition-keep-to-play = kept: needed to play correctly (length, seeking, volume, cue points or loops)
disposition-keep-part-of-image = kept: part of the picture, shows nothing the picture doesn't
disposition-warn = can't be fixed automatically
disposition-blocks = needs your decision

decision-tracked-changes = Tracked changes can hide deleted text. Clean again with --accept-changes (keep the text as it reads now) or --reject-changes (go back to the text before the changes).

## Values

value-fields =
    { $count } { $count ->
        [one] field
       *[other] fields
    }
value-changes =
    { $count } { $count ->
        [one] change
       *[other] changes
    }
value-earlier-versions =
    { $count } { $count ->
        [one] earlier version
       *[other] earlier versions
    }
value-scripts =
    { $count } { $count ->
        [one] script
       *[other] scripts
    }
size-bytes = { $count } bytes
orientation-upright = upright
orientation-180 = rotated 180°
orientation-clockwise = rotated 90° clockwise
orientation-counterclockwise = rotated 90° counterclockwise
orientation-mirrored = mirrored
orientation-unknown = unknown

## File types

format-jpeg = JPEG image
format-png = PNG image
format-webp = WebP image
format-pdf = PDF document
format-docx = Word document
format-xlsx = Excel workbook
format-pptx = PowerPoint presentation
format-zip = ZIP archive
format-tar = TAR archive
format-gzip = gzip-compressed file
format-mp4 = MP4 video
format-mov = QuickTime video
format-m4a = MPEG-4 audio
format-mp3 = MP3 audio
format-flac = FLAC audio
format-ogg = Ogg audio
format-gif = GIF image
format-bmp = BMP image
format-tiff = TIFF image
format-dng = DNG raw photo
format-mkv = Matroska video
format-webm = WebM video
format-odt = OpenDocument text
format-ods = OpenDocument spreadsheet
format-odp = OpenDocument presentation
format-odg = OpenDocument drawing
format-epub = EPUB e-book
format-wav = WAV audio
format-heic = HEIC image
format-avif = AVIF image
format-compound = old-format or password-protected Office file
format-folder = folder
format-file = file

## What happened to each file

outcome-skipped = skipped: { $reason }
outcome-failed = failed: { $reason }
outcome-needs-decision = needs your decision
outcome-copied = copied without cleaning: MetaScrub can't read this type of file, so it may still contain hidden information
outcome-would-copy = would be copied without cleaning: MetaScrub can't read this type of file, so it may still contain hidden information
outcome-removed = removed: a junk file left by the operating system
outcome-would-remove = would be removed: a junk file left by the operating system
outcome-verified = no hidden metadata left
outcome-remaining = still contains hidden metadata
outcome-nothing-found = No hidden metadata found.

skip-old-office = old-format (.doc, .xls, .ppt) and password-protected Office files aren't supported
skip-unsupported = { $format } files aren't supported yet
skip-unknown = MetaScrub can't read this type of file
skip-not-regular = not a regular file
skip-symbolic-link = it's a shortcut (symbolic link), not followed
skip-already-cleaned = looks already cleaned
skip-encrypted = it's encrypted

failure-io = couldn't read the file
failure-malformed = the file is damaged or not what it claims to be
failure-limit = the file exceeds MetaScrub's safety limits
failure-unsupported = the file uses a feature MetaScrub can't handle safely, so it was left alone
failure-unsafe-path = it contains a file whose path leads outside it (like ../), which could overwrite other files when extracted, so it was left alone
failure-cancelled = cancelled before it finished
failure-incomplete = MetaScrub checked the cleaned copy and it still had hidden information, so nothing was written. This is a bug in MetaScrub; please report it

checksum = SHA-256
checksum-before = SHA-256 before
checksum-after = SHA-256 after

## Summary line, its parts joined with commas

summary-inspected =
    { $count } { $count ->
        [one] file
       *[other] files
    } inspected, { $metadata } with hidden metadata
summary-cleaned =
    { $count } { $count ->
        [one] file
       *[other] files
    } cleaned
summary-would-clean =
    { $count } { $count ->
        [one] file
       *[other] files
    } would be cleaned
summary-copied = { $count } copied without cleaning
summary-would-copy = { $count } would be copied without cleaning
summary-junk-removed =
    { $count } { $count ->
        [one] junk file
       *[other] junk files
    } removed
summary-junk-would-remove =
    { $count } { $count ->
        [one] junk file
       *[other] junk files
    } would be removed
summary-verified =
    { $count } { $count ->
        [one] file
       *[other] files
    } verified clean, { $remaining } still with hidden metadata
summary-skipped = { $count } skipped
summary-decisions =
    { $count } { $count ->
        [one] needs
       *[other] need
    } your decision
summary-failed = { $count } failed
summary-cancelled = { $count } not processed because the run was stopped

hint-values-hidden = Values are hidden so this report is safe to share. Use --show-values to see them.
hint-attributes = With --in-place or --output, MetaScrub removes what the file system stores with it, even though it can't read the file.
hint-junk = Junk files can be removed with --remove-junk, together with --in-place or --output.
hint-name = File names that show a date, phone or app can be replaced with neutral ones (like image-001.jpg) with --rename.
limitations = MetaScrub removes hidden metadata only. It can't remove what's visible in a file (faces, places, text), and it doesn't make you anonymous.

## Command line

stopping = Stopping after the files in progress. Press Ctrl+C again to stop now.
error-remove-junk = --remove-junk needs --in-place (to delete junk files) or --output (to leave them out of the copy). Without them, MetaScrub never changes your folders.
error-folder = '{ $path }' is a folder. Use -r to process folders and everything inside them.
log-written = Diagnostic log written to
log-not-created = couldn't create the log file
log-level = METASCRUB_LOG must be one of off, error, warn, info, debug or trace

## Desktop app

app-drop-here = Drop files or folders here to see what's hidden in them
app-drop-release = Release to inspect
app-choose-files = Choose files…
app-choose-folder = Choose a folder…
app-add-more = Inspect other files…
app-clean = Clean
app-cleaned-all = Cleaned
app-stop = Stop
app-stopping = Stopping after the files in progress…
app-busy = Wait for the current run to finish, or stop it.
app-working = Working…
app-files = Files
app-sort = Sort by
app-sort-name = Name
app-sort-status = What needs attention
app-sort-found = Hidden metadata found
app-select-file = Select a file to see what's hidden in it.
app-saved-as = Cleaned copy:
app-values-hidden = Values are hidden. Turn on “Show the hidden values” in Options to see them.
app-status-found = Hidden metadata found
app-status-nothing = Nothing hidden found
app-status-cleaned = Cleaned
app-status-would-clean = Would be cleaned
app-status-copied = Copied without cleaning
app-status-would-copy = Would be copied without cleaning
app-status-removed = Junk file removed
app-status-would-remove = Junk file would be removed
app-status-verified = No hidden metadata
app-status-remaining = Still has hidden metadata
app-status-skipped = Skipped
app-status-failed = Failed
app-status-needs-decision = Needs your decision
app-status-cancelled = Not processed
app-decision-accept = Accept the changes and clean
app-decision-reject = Reject the changes and clean
app-options = Options
app-close = Close
app-save-heading = Where to save cleaned files
app-save-next = Next to the originals (photo.clean.jpg)
app-save-folder = In a folder
app-save-folder-choose = Choose folder…
app-save-folder-none = No folder chosen yet
app-save-in-place = Replace the originals
app-save-in-place-note = The originals are overwritten. MetaScrub asks before doing it.
app-saving-next = Cleaned copies go next to the originals.
app-saving-folder = Cleaned copies go to:
app-saving-in-place = The originals will be replaced.
app-change = Change
app-keep-heading = Keep
app-keep-color-profile = Any color profile, not only standard ones
app-keep-file-times = The current date on cleaned files, instead of 1980-01-01
app-keep-comments = Comments in Office and PDF documents (every author shown as “Author”)
app-keep-attachments = Files attached to PDF documents
app-keep-book-info = The author, publisher and ISBN of e-books
app-keep-location = Where maps and aerial pictures lie on Earth (GeoTIFF); photo locations are always removed
app-strip-orientation = Also remove the rotation setting (the picture may then show sideways)
app-more-heading = More
app-remove-junk = Delete junk files the operating system leaves in folders
app-remove-junk-note = Only when saving in a folder or replacing the originals.
app-rename = Give files whose names show a date, phone or app a neutral name
app-show-values = Show the hidden values
app-checksums = Show SHA-256 checksums
app-confirm-title = Replace the original files?
app-confirm-body = The originals will be overwritten with the cleaned copies. This can't be undone.
app-confirm-yes = Replace the originals
app-cancel = Cancel
app-export-text = Save report as text
app-export-json = Save report as JSON
app-exported = Report saved to
app-about = About
app-about-title = About MetaScrub
app-version = Version
app-about-text = MetaScrub removes hidden metadata from your files. It works only on your computer: it never connects to the internet and never sends your files anywhere.
app-releases = See new versions on GitHub
app-limits-title = What MetaScrub can't do
app-limit-visible = Remove what you can see or hear in the file itself: faces, places, street signs, text in a picture.
app-limit-watermarks = Remove invisible watermarks or the traces a camera's sensor leaves in pictures.
app-limit-anonymity = Make you anonymous.
app-limit-delete = Securely erase the originals. When they're replaced, the old contents may still be recoverable from the disk.
app-limit-unreadable = Clean files it can't read. They're copied or skipped and always shown as not cleaned.
app-limit-content = Remove what a document says: its text, hidden text, speaker notes or form values.
