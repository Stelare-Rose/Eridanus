# Eridanus
Eridanus is a supplementary project in the Constellation Project. A file format and parser meant to be used by other Constellation projects (e.g. Pyxis, Horologium) as a reusable storage layer. Eridanus is currently designed around two principles, which are **determinism** (one correct way to do a thing), and **human-readability**. Eridanus is also inspired by TOML, with inspiration from Markdown frontmatter.

The parser and serializer are both written in Rust, and currently is not available in cargo.

The name is drawn from the river constellation, "Eridanus".

> This project was originally a study in file parsing, but now is load-bearing infrastructure for the Constellation Projects. However, for most use cases, I recommend using TOML, Frontmatter, or JSON, as Eridanus was not designed for general use.

# Overview
Eridanus files use the `.eri` extension. Each file will compile to a single object, intended to be roughly equivalent to a row in a SQL table (excluding helper tables).

Values are typed using sigils rather than a type declaration.

Each file carries its own schema and version in an envelope at the top:
```
schema = namespace:filetype
version = v(version code)
```
Eridanus doesn't enforce a specific versioning scheme. Consuming applications may use their own.
> `.eri` stands for "eccentric readable information", because I needed an acronym, and this whole project is admittedly unneccessary.

# Usage
As this project is not yet published in cargo, usage can be done by adding it manually to the dependency section of your `cargo.toml`

Example:
```
[dependencies]
constellation-eridanus = { git = "https://git.starrytea.cc/Constellation-Project/Eridanus.git", rev = "40b0e1b789" }
```

# File Structure
```
schema = namespace:filetype
version = v(version code)
===content===
(user-defined content)
===body===
(optional markdown)
```
Notes:
- The envelope only ever contains those two fields
- The `===body===` delimiter is optional if and only if there is no markdown body
- The parser strips comments and **sorts content** alphabetically by key on serialization (This is intentional to ensure determinism)

## Types (Sigils)
|Sigil|Type|Notes|
|-|-|-|
|`@`|Date|YYYY-MM-DD|
|`&`|DateTime|ISO 8601|
|`#`|Int||
|`%`|Float||
|'?'|Bool||
|`"`|String|No Sigil, wrap in `""`|

Note: Strings escape `\` -> `\\` and `"` -> `\"`

Other symbols:
|Symbol|Meaning|
|-|-|
|`*id:"value"`|id-value pair, id paired with human-readable string value|
|`!null`|null|
|`;`|Comment (only if its the first character of a line)|

For id-value pairs, the id can be any type (but will be parsed as a string), and the value after `:` will also always be parsed as a string (with the same escape rules). The key must not contain `:` and must not be empty. (The value may be empty, however must still be quoted).

## Subfields
Dot notation builds objects
```
date.start = @2026-05-23
date.end = @2026-05-24
```
A key cannot be both a leaf and a parent. The following will error:
```
date = @2026-05-12

; errors because leaf and object are keyed with "date"
date.start = @2026-05-23
```

## Arrays
Arrays wrap values in `[]` with the type in front (strings don't have a sigil, wrap each value with `""` instead.)
```
example = #[1, 5, 6]
example-string = ["This", "Is", "An", "Array"]
```
id-pairs are also allowed
```
example-string-id-pair = *[id:"value", id2:"value2"]
```

## Markdown Body
If present, the markdown section is always last. Any text after `===body===` is treated as raw plaintext, no escaping. Note that `;` is also read as literal within the body section.

## Design Advisories
The following are personal recommendations I've discovered while using `.eri` files.
- Prefer UUIDv7 for File IDs and Names when needed. To prevent conflict, I prefer `name-uuidv7.eri` as my standard format
- Store times in UTC for DateTime types.
- For ranges with a clear start and end, prefer the notation of .start and .end and parse it yourself in your application, rather than storing a long array
- For ranges with a start and end in the middle, or one without a clear start and end, prefer to use an array of values
- Note that this format only supports single-dimension arrays.
- Note that the second part of the key-value pair is read by the parser, however its recommended to use the key to resolve the value from another place, as the value is intended to be a potentially stale human-readable entry.
- Unknown fields should be ignored.
- Use .enum as a leaf value if you ever need to represent a adt-style enum with fields

# Roadmap
- [ ] Proper Error Types (Currently using raw strings, may change to Anyhow)
- [ ] Macros to translate `eri` types to objects in the consumer application

# License
This project is under the MIT License - see LICENSE file
