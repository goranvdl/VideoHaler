# VideoHaler for Windows 11

[Download the Windows x64 installer](https://github.com/goranvdl/VideoHaler/releases/download/v1.1.0/VideoHaler-Setup-1.1.0-x64.exe) · [Nederlandse handleiding](GEBRUIK.md) · [Troubleshooting](#troubleshooting)

## Installation and language

1. Allow 600 MB of free space. [Verify the installer](../README.md#get-started) before opening it. This preview is unsigned. Stop if you are unsure of the source or the checksum does not match.
2. Run `VideoHaler-Setup-1.1.0-x64.exe`. Select **Create a desktop shortcut** if you want one. Leave **Launch VideoHaler** checked. You can also launch it from the Start menu.
3. English is selected by default. To switch to Dutch, click **Nederlands** on the first screen. Later you can use **Settings → Appearance → Nederlands** or **Instellingen → Weergave → English**. Your choice is saved automatically.
4. Click **Install all tools**. VideoHaler fetches the four programs from the publishers’ GitHub releases, checks the files and installs them in the app folder. This takes about 187 MB of downloads. Wait for the queue to appear. If the tools are already installed, you may see the queue immediately.

![First launch with the language picker and Install all tools button](../dist/screenshots/20-start-en.jpg)

The Windows file picker and system dialogs follow Windows language settings. Messages from tasks started before a language change may retain their original wording.

![Settings with English and Nederlands under Appearance](../dist/screenshots/23-language.jpg)

## Your first download

Copy an individual video link you have permission to download. Select **Video** or **Audio only** and press **Ctrl+V**. You can also click **Paste and download** or type the address and press **Enter**. Leave the app running while it downloads, merges and checks your file. After **Completed**, choose **Open file** or **Show in File Explorer**. Your Windows Downloads folder is the default.

- **Review links first.** Turn off **Settings → Downloads → Start automatically on paste**. You can then paste, edit and press **Enter**. The **Paste and download** button always starts immediately.
- **Save several videos.** Paste one URL per line and click **Add valid links** after reviewing the counts. The queue starts two tasks at once by default. You can set **Concurrent downloads** from one to four.
- **Change the output folder.** Use **Settings → Downloads → Choose folder…**. Output settings apply to new tasks. Earlier tasks keep their original destination and format.
- **Keep the best picture.** Leave **Best quality** selected or limit resolution to 720p, 1080p, 1440p or 2160p. The shorter side determines the limit for vertical video. VideoHaler prefers MP4. If asked, choose MKV for the best available stream or a compatible MP4 option.
- **Save audio.** Select **Audio only** under **Settings → Downloads**. M4A preserves an existing AAC track when possible. Choose MP3 for older players or **Original audio** to keep the original format.

**Cancel** stops an active task. **Retry** starts a fresh attempt. **Remove from list** and **Clear completed** leave your saved files in place. If a name is taken, VideoHaler adds a number. Closing the app ends unfinished downloads.

## Troubleshooting

| Problem | What to do |
| --- | --- |
| The tools did not install | Check your internet connection and free space, then click **Install all tools** again. If GitHub is blocked, use the [offline option](#offline-installation). |
| Missing or damaged tools | Wait for active tasks to finish. Open **Settings → Maintenance → Repair tools…** and select **Install all tools**. Existing files are checked and the missing or damaged ones are replaced. |
| A site stopped working | Try **Settings → Maintenance → Check now**. If the problem started after an update, use **Restore previous version** when available. |
| A link fails | Use a full HTTP or HTTPS address for one accessible video. Playlists, channels and live streams are unsupported. For a 429 error, wait and lower the number of simultaneous downloads. |
| The disk is full | Free space for temporary media and the final file. If prompted to choose a different folder, keep the app open while selecting it so the prepared file can be saved. |
| A video will not play | Try a player that supports the video's codec. MP4 can contain H.264, HEVC or AV1. |

When reporting an error, include the app version from **Settings → Maintenance → About VideoHaler**, the step that failed and any relevant **Details**. Remove private links and local paths before sharing.

## Offline installation

The Windows installer can run offline. On another computer, save all five original files in the same folder and copy that folder to the destination PC. Keep the filenames and leave both ZIP archives compressed.

- [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe)
- [SHA2-256SUMS](https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/SHA2-256SUMS)
- [SHA2-256SUMS.sig](https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/SHA2-256SUMS.sig)
- [deno-x86_64-pc-windows-msvc.zip](https://github.com/denoland/deno/releases/download/v2.9.10/deno-x86_64-pc-windows-msvc.zip)
- [ffmpeg-9.1-essentials_build.zip](https://github.com/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip)

Choose **Choose local folder…** on the first screen. VideoHaler checks the hashes and verifies the signed yt-dlp list. Replace any rejected files with fresh copies. You can disable automatic yt-dlp updates on this screen.

## Privacy and removal

VideoHaler processes individual links, reads the clipboard when you paste and keeps no download history. It does not import browser cookies. Media sites and thumbnail servers receive requests. Only use sources you have permission to download from under their terms.

The optional update check contacts GitHub at most once per 24 hours automatically. Verified yt-dlp updates activate when the queue is idle. Use a new installer to update VideoHaler itself. If a release changes the FFmpeg or Deno version, use **Repair tools…** after upgrading.

Uninstall from **Windows Settings → Apps → Installed apps → VideoHaler**. Your media stays in place. Preferences are kept by default in `%LOCALAPPDATA%\VideoHaler\settings.json`. To remove this file select **Also delete my settings**. Earlier versions of yt-dlp may remain in the `engines` subfolder.
