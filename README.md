# nu_plugin_ccl

A [Nushell](https://www.nushell.sh/) plugin for parsing and generating [CCL (Categorical Configuration Language)](https://chshersh.com/blog/2025-01-06-the-most-elegant-configuration-language.html).

## Features

- **`from ccl`**: Parse CCL input into Nushell structured data (Records and Lists).
  - Supports standard CCL syntax (`key = value`).
  - **Smart List Parsing**: heuristic support for vertical lists (indented blocks starting with `=`), converting them into proper Nushell Lists.
  - **Recursive Embedding**: recurses into string values to parse nested CCL structures embedded within strings (arbitrary depth).
- **`to ccl`**: Serialize Nushell data into CCL format.
  - Generates standard `key = value` pairs.
  - **Vertical Lists**: serializes Lists using the vertical format (`  = item`).
  - **Indented Nesting**: serializes nested Records using indentation.
  - Smart string quoting.

## Installation

```bash
cargo install --path .
plugin add target/debug/nu_plugin_ccl
```

## Usage

### Parsing CCL

```nu
"
server =
  port = 8080
  host = localhost
" | from ccl
```

**Output:**
```text
╭────────┬──────────────────────╮
│        │ ╭──────┬───────────╮ │
│ server │ │ host │ localhost │ │
│        │ │ port │ 8080      │ │
│        │ ╰──────┴───────────╯ │
╰────────┴──────────────────────╯
```

### Generating CCL

```nu
{
  details: {
    age: 30
    hobbies: [coding, gaming]
  }
} | to ccl
```

**Output:**
```ccl
details =
  age = 30
  hobbies =
    = coding
    = gaming
```

## Supported Formats

### Vertical Lists
CCL uses vertical alignment for lists:

```ccl
items =
   = item1
   = item2
```

This plugin correctly parses this into a List `[item1, item2]` and serializes Lists back into this format.

### Nested Structures
Nested records are indented:

```ccl
parent =
  child = value
```
