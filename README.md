<h1 align="center">Speedgrade Cc - Color Grading and Scopes Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6366f1?style=flat" alt="Version 2026"></p>

<p align="center"><i>Speedgrade Cc - color grading software, LUT loader, video scopes, primary color correction</i></p>

<p align="center"><img src="./assets/cover.png" alt="Speedgrade Cc on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Click to Install</h2>

<p align="center">
  <a href="https://gurichardson.github.io/speedgrade-cc/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a waveform monitor overlay that can be docked beside the viewer or floated onto a second display.
* Improved LUT loading speed for 33x33x33 .cube files, cutting apply time on 4K timelines by roughly half.
* Fixed a bug where loading a .3dl LUT after a .cube LUT left the previous grade applied to the scopes.
* Added per-clip grade reset in the timeline context menu, restoring the clip to its pre-grade state without touching the track grade.
* Removed the legacy 8-bit preview path, so all viewers now render through the 10-bit pipeline.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Docked waveform overlay, faster .cube loading, per-clip grade reset |
| 2026.1 | 2026-01-14 | 10-bit viewer pipeline, new vectorscope graticule, .3dl import fixes |
| 2025.4.2 | 2025-11-20 | Crash fix on multi-monitor docks, LUT folder watcher |
| 2025.4.1 | 2025-10-08 | Primary wheel keyboard entry, histogram smoothing option |
| 2025.4 | 2025-09-23 | New scopes layout, .cube export presets, project format update |

## Core features

* Applies primary color correction with lift, gamma, gain, and offset wheels plus numeric entry for each channel.
* Loads LUTs in .cube, .3dl, and .look formats and stacks up to four correction layers per clip.
* Monitors grades with waveform, vectorscope, histogram, and parade scopes rendered from the graded output.
* Reads and writes project files (.sgc) that keep grades, LUT references, and scope layout together.
* Exports graded stills as PNG, TIFF, or DPX at the timeline resolution.
* Supports Rec.709, Rec.2020, and DCI-P3 working color spaces with per-project selection.
* Watches a configured LUT folder so newly copied files appear in the LUT browser without a restart.
​
## Migration from previous versions

Version 2026.2 keeps the 2025.4 project format, so existing .sgc files open without conversion. The main change for existing users is the removal of the 8-bit preview path: any project saved with 8-bit preview enabled will open with 10-bit preview instead, and the old preview toggle is gone from the View menu. LUT references stored as absolute paths continue to resolve, but LUTs that lived inside the old install directory must be moved to a folder of your choice.
​
To upgrade, close Speedgrade Cc, copy your LUT folder and any custom scope layouts out of the previous install directory, then run the 2026.2 installer. After first launch, open Settings, Color, and point the LUT folder watcher at the folder you copied. Project files in your Documents folder are left in place and need no import step.

## FAQ

### Can I stack a LUT on top of a primary grade on the same clip?

Yes. Each clip holds a primary correction plus up to four LUT layers, and the layers apply in the order shown in the LUT panel. Drag a row to change the order, and toggle the checkbox to bypass a layer without deleting it.

### Do the scopes measure the signal before or after the grade?

Scopes read the graded output by default. To inspect the untouched source, switch the scope source to Input in the scope panel header; the setting applies to all four scope types at once.

### What happens to my grade if a LUT file is moved or deleted?

The clip keeps its LUT reference and flags the layer as missing in the LUT panel. Grades on other layers stay intact, and re-pointing the LUT folder watcher at the new location restores the layer.

### Can I export a grade as a LUT for use in another editor?

Yes. Right-click a clip, choose Export LUT, and pick .cube at 17, 33, or 65 grid size. The export bakes the primary correction and all enabled LUT layers into a single file.
​
## Notes

Speedgrade Cc is a product name of its publisher. Windows is a trademark of Microsoft Corporation. LUT formats referenced (.cube, .3dl, .look) are file format names used for compatibility; no endorsement by their originators is implied.

<!-- m:a2db34df9d -->

