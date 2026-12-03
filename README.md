<h1 align="center">Scrivener IOS Pro - Manuscript Writing Studio on Windows 10/11</h1>

<p align="center"><i>Scrivener IOS Pro is a long-form writing environment for Windows that organizes drafts, research, and notes into a single project file. Novelists, dissertation writers, and anyone wrestling with a book-length document tend to reach for it when a plain word processor stops being enough.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0a65c2?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Scrivener IOS Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://mendes492.github.io/scrivener-ios-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Scrivener IOS Pro

Scrivener IOS Pro is a manuscript studio: a writing program from the Scrivener line that keeps every part of a long document, from outline to finished export, inside one project. Unlike a conventional word processor, which treats a book as one enormous page, it lets you break the work into scenes and sections that can be reshuffled without cut-and-paste surgery.

The program was built for people whose writing generates a lot of supporting material. On Windows it holds the draft, the research folder with PDFs and images, character and setting notes, and the compile settings that turn all of it into a manuscript, all in one place. It sits comfortably beside your reference manager and your backup tool rather than replacing them: you write in Scrivener IOS Pro, and everything else keeps doing its own job.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.5 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | 1280x720 display | 1920x1080 display, internet for activation |
| Storage | 500 MB free space | 2 GB free space on an SSD |
| Project size | Single project up to 200 MB | Projects above 200 MB split across research folders |

## What It Does

* Organizes a manuscript into a binder tree of folders, documents, and scenes that can be dragged into any order.
* Displays synopses as corkboard index cards so you can rearrange plot or chapter structure visually.
* Stores research material, including PDFs, images, and web clippings, inside the same project as the draft.
* Compiles the draft into DOCX, PDF, EPUB, and plain-text manuscripts using saved format presets.
* Snapshots each document before a revision so earlier versions can be compared and restored.
* Tracks word and character counts per document, per folder, and across the whole project against a session target.
* Searches across draft and research together, with results grouped by document.

## Why It's Useful

A book manuscript is rarely one file in practice. It is chapters, scene fragments, deleted passages you might want back, interview transcripts, and a folder of source PDFs. Keeping that in a normal word processor means either one unwieldy document or a directory of files you have to assemble by hand every time you export. Scrivener IOS Pro keeps the whole thing in one project, so moving a chapter is a drag rather than a copy-paste marathon.

Academic writers feel this most acutely. A dissertation has a literature review built from dozens of sources, footnotes that shift as the argument changes, and a formatting requirement that changes by department. Having the sources, the notes, and the draft in one searchable place removes the constant switching between a reference manager, a notes app, and the document itself.

The snapshot and compile features solve a quieter problem: the fear of losing work or breaking formatting at the end. You can revise freely knowing earlier versions are saved, and the export step is a saved preset rather than an afternoon of reformatting.

## Getting Started

1. Download the installer from the releases section above, run it, and accept the default install location.
2. Launch Scrivener IOS Pro and choose New Project, then pick the Novel or Blank template depending on whether you want chapter scaffolding.
3. Open File > Save As and point the project at a folder that your backup tool already watches.
4. In the binder, right-click the Manuscript folder, choose Add > Text, and type a first scene.
5. Press the compile button in the toolbar, choose the DOCX preset, and export to confirm the round trip from draft to manuscript works.

## Common Tasks

**Restructure a chapter.** Open the corkboard view for the chapter folder, drag the index cards into the new order, and the binder updates to match. The underlying documents do not change, only their position in the manuscript.

**Attach a source PDF to a scene.** Drag the PDF from File Explorer into the Research folder in the binder, then right-click the scene and add a document reference pointing to it. The PDF opens in a split pane beside the draft.

**Set a daily word target.** Open Project > Project Targets, enter the session goal, and the status bar tracks progress as you type across all documents. The count resets when you start a new session.

**Export a submission-ready manuscript.** Open File > Compile, select the Manuscript format, choose DOCX, and press Compile. The preset applies your chapter headings, scene breaks, and front matter automatically.

## FAQ

### Can I import an existing Word document into a project?

Yes. Use File > Import > Files and select the DOCX; Scrivener IOS Pro splits it into documents at heading styles if you enable that option during import.

### Does the corkboard work for non-fiction outlining?

It does. Any folder can be viewed as a corkboard, so a chapter of an academic thesis or a set of report sections can be rearranged the same way a novel's scenes are.

### Where are my projects stored on disk?

Each project is a single .scriv folder in the location you chose when creating it. You can move it like any other folder, but keep it out of cloud sync services that rewrite files while the project is open.

### Can I compile to EPUB for self-publishing?

Yes. The compile presets include EPUB output with chapter splitting and metadata fields, which you can adjust under Compile > Formatting before exporting.

## Notes

Scrivener is a product of Literature & Latte. Scrivener IOS Pro is an independent Windows build distributed here; all trademarks belong to their respective owners.