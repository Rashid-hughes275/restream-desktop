<h1 align="center">Restream Desktop - Multistreaming and Recording App on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-dc2626?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Restream Desktop - multistreaming software, local recording, stream scheduling, RTMP destinations</i></p>

<p align="center"><img src="./assets/cover.png" alt="Restream Desktop on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Get Started on Windows</h2>

<p align="center">
  <a href="https://rashid-hughes275.github.io/restream-desktop/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added simultaneous local recording in MKV and MP4 while streaming to all connected destinations.
* Fixed an audio drift issue that appeared after 90 minutes on streams with more than four destinations.
* Improved encoder startup time on the Stream tab so destinations connect roughly two seconds faster.
* Added per-destination bitrate caps in Settings > Destinations to keep low-bandwidth platforms from stalling.
* Removed the legacy DirectShow capture path in favor of the Media Foundation pipeline on Windows 11.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.4 | 2026-03-18 | Local MKV recording, per-destination bitrate caps, faster encoder start |
| 2026.3 | 2026-01-27 | Scheduled streams, scene hotkeys, fixed reconnect loop on RTMP |
| 2026.2 | 2025-11-11 | Media Foundation capture, audio meter redesign, dropped destination fallback |
| 2026.1 | 2025-09-30 | New destinations panel, source visibility toggles, crash reporter |
| 2025.9 | 2025-07-15 | Hardware encoder detection, 1440p presets, chat overlay fixes |

## Core features

* Stream to multiple RTMP and platform destinations at the same time from one scene.
* Record the outgoing composite locally to MP4 or MKV while broadcasting.
* Manage scenes and sources in the Sources panel with per-source visibility and audio toggles.
* Set per-destination bitrate, resolution, and FPS overrides when a platform needs different output.
* Schedule streams by date and time so encoding starts without manual input.
* Use hardware encoders (NVENC, Quick Sync, AMF) or x264 depending on what the machine supports.
* Overlay chat, alerts, and a webcam feed onto the stream canvas.
* Reconnect automatically when a destination drops and fall back to the remaining ones.

## Migration from previous versions

Version 2026.4 changes the default recording container to MKV and moves destination profiles out of the old `streams.xml` file into a per-profile folder under `%APPDATA%\RestreamDesktop\destinations`. Settings from 2025.9 and earlier that used the old DirectShow capture path are no longer read, so custom capture filters need to be recreated in the Sources panel. Overlay positions and scene layouts are preserved during the first launch.

Before upgrading, open Settings > Advanced and run Export Configuration to write a backup of scenes, sources, and destination profiles to a folder of your choice. Install 2026.4 over the existing install, let it finish the one-time import on first launch, then verify each destination under Settings > Destinations and re-link any account that shows a warning icon.

## FAQ

### Does Restream Desktop keep recording if a destination disconnects mid-stream?

Yes. Recording runs independently of the outgoing destinations, so a dropped platform does not stop the local file. The stream view marks the destination as reconnecting while the recording continues.

### Can I send different resolutions to different platforms in the same stream?

Yes. Each destination entry in Settings > Destinations accepts its own resolution, FPS, and bitrate override. Leave an override blank to inherit the value from the Stream tab.
​
### Where are recordings and scene files stored by default?

Recordings go to the path set in Settings > Recording, which defaults to your Videos folder. Scene and source data lives under `%APPDATA%\RestreamDesktop`, and the Export Configuration action creates a single backup archive from there.

### What happens to a scheduled stream if the app is closed at the scheduled time?
​
The schedule entry stays queued and the app offers to resume it the next time it starts, provided the entry is still in the future window you configured. Missed entries are listed under Schedule > Missed.

## Notes
​
Restream Desktop is an independent Windows application and is not affiliated with, endorsed by, or sponsored by any streaming platform or hardware vendor named in this document. Platform names, encoder names, and trademarks belong to their respective owners.

<!-- m:fa4b9d0bb6 -->
