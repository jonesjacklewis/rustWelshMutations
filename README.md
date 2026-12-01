# treiglad

[![crates.io](https://img.shields.io/crates/v/treiglad.svg)](https://crates.io/crates/treiglad)
[![Licence: MIT](https://img.shields.io/crates/l/treiglad.svg)](LICENSE)

A command-line tool for applying Welsh initial consonant mutations (*treigladau*), written in Rust.

```sh
$ treiglad meddal cath
gath

$ treiglad trwynol Caerdydd
Nghaerdydd

$ treiglad llaes Caerdydd
Chaerdydd
```

## What are mutations?

In Welsh, the first letter of a word can change depending on the words around it. *Caerdydd* (Cardiff) becomes *i Gaerdydd* (to Cardiff), *yng Nghaerdydd* (in Cardiff) and *a Chaerdydd* (and Cardiff). These changes are called mutations, and there are three of them: soft, nasal and aspirate. Knowing when and how to apply them is one of the trickier parts of learning Welsh.

`treiglad` applies the change for you. You tell it which mutation and which word, and it gives you the mutated form.

## Installation

You'll need [Rust](https://www.rust-lang.org/tools/install) installed. Then install from [crates.io](https://crates.io/crates/treiglad):

```sh
cargo install treiglad
```

To install the latest unreleased version from GitHub instead:

```sh
cargo install --git https://github.com/jonesjacklewis/rustWelshMutations
```

To update later, run `cargo install treiglad` again.

## Usage

```sh
treiglad <MUTATION> <WORD>
```

| Mutation | Welsh name | Example |
|:---|:---|:---|
| Soft | `meddal` | `treiglad meddal cath` → `gath` |
| Nasal | `trwynol` | `treiglad trwynol tad` → `nhad` |
| Aspirate | `llaes` | `treiglad llaes pen` → `phen` |

Run `treiglad --help` for all options.

## Mutation rules

| Original | Soft (`meddal`) | Nasal (`trwynol`) | Aspirate (`llaes`) |
|:---:|:---:|:---:|:---:|
| p | b | mh | ph |
| t | d | nh | th |
| c | g | ngh | ch |
| b | f | m | none |
| d | dd | n | none |
| g | *(dropped)* | ng | none |
| m | f | none | none |
| ll | l | none | none |
| rh | r | none | none |

For example:

| Word | Soft | Nasal | Aspirate |
|:---|:---|:---|:---|
| pen (head) | ben | mhen | phen |
| tad (father) | dad | nhad | thad |
| cath (cat) | gath | nghath | chath |
| bara (bread) | fara | mara | bara |
| gardd (garden) | ardd | ngardd | gardd |
| llaw (hand) | law | llaw | llaw |

Words starting with any other letter are left unchanged. That includes the Welsh digraphs `ch`, `dd`, `ph` and `th`, which look like they start with a mutable letter but never mutate (*chwaer* stays *chwaer*).

A capital first letter is kept (*Caerdydd* → *Nghaerdydd*).

## Limitations

`treiglad` applies a mutation to a single word. It doesn't decide *whether* a word should mutate, which depends on grammar and the words before it.

It also doesn't yet handle the known exceptions. For example, feminine singular nouns beginning with `ll` or `rh` don't mutate after the definite article *y* (*y llaw*, not *y law*).

Words written entirely in capitals keep only their first capital (`CAERDYDD` → `Gaerdydd`).

## Development

```sh
cargo test     # run the tests
cargo clippy   # lint
cargo fmt      # format
```

## Licence

[MIT](LICENSE)

---

Made by [Jack Jones](https://jackljones.com).
