<h1 align="center">Synalyze IT Pro - Binary File Format Grammar Editor on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2563eb?style=flat&labelColor=161b22" alt="Version 2026"></p>
​
<p align="center"><i>Synalyze IT Pro - binary format analysis, grammar editor, hex structure inspection, reverse engineering</i></p>

<p align="center"><img src="./assets/cover.png" alt="Synalyze IT Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Click to Install</h2>
​
<p align="center">
  <a href="https://valentina-gomes-4.github.io/synalyze-it-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A firmware reverse engineer who has used Synalyze IT Pro for about four years. Most days are spent pulling apart vendor container formats, proprietary log files, and oddball embedded image blobs, building grammars so that the bytes stop looking like noise.

## Opening question

> Q: What does a normal day with Synalyze IT Pro look like?

The day starts with a suspicious file and a hex view. The user opens it, spots repeating stride patterns, and starts sketching a grammar in the Grammar Editor, defining fields and structs as they go. Once the structure holds, the Structure Tree shows the whole file parsed, and the work shifts from guessing to confirming.

## On the workflow

> Q: How do you start a new format analysis?

Usually by dragging the sample onto Synalyze IT Pro and looking at the Hex View with the Value Inspector open. The user checks alignment and recurrence first, then creates a new grammar in the Grammar Editor and adds fields incrementally. The live re-parse tells them immediately whether a field definition fits or needs adjusting.

> Q: What happens in the middle of a session?

The middle is where the Structure Tree earns its keep. The user sets breakpoints and steps through nested structs, compares two sample files side by side, and uses the Grammar Editor's test panel to check offsets. When a field comes out garbage, it is almost always a wrong endianness setting or a missed padding byte.

> Q: How do you wrap up and hand a format over?
​
The user exports the finished grammar as XML so a colleague can load it, and attaches a short annotation sheet. For deliveries, a hex dump with the parsed structure columns is generated and pasted into the ticket. Anything unresolved gets flagged right inside the grammar comments, not in a separate document.

## Hot takes

| Topic | Hot take |
|---|---|
| Regex fields | worth learning early |
| Endianness defaults | overrated, set it explicitly |
| Deep nesting | flatten it early |
| Live re-parse | best kept on always |
| XML export | underused for sharing |

## Closing question

> Q: What would you tell someone starting with Synalyze IT Pro today?

Adopt one habit from day one: name every field in the Grammar Editor as you define it, even the throwaway ones. Unnamed offsets become unreadable within an hour, and a named grammar turns into documentation for free. It costs five seconds and saves a weekend.
​
## Notes

Synalyze IT Pro is a product of Synalyze. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Grammar format details, file handling behavior, and export output may change between releases.

<!-- m:7d7a5a97a8 -->
