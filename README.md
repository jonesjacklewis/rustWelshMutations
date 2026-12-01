# treiglad

A command-line tool for applying Welsh initial consonant mutations (*treigladau*), written in Rust.

```sh
$ treiglad meddal cath
gath

$ treiglad meddal Caerdydd
Gaerdydd
```

## What are mutations?

In Welsh, the first letter of a word can change depending on the words around it. *Cath* (cat) becomes *ei gath e* (his cat), and *Caerdydd* becomes *i Gaerdydd* (to Cardiff). These changes are called mutations, and knowing when and how to apply them is one of the trickier parts of learning Welsh.

`treiglad` applies the change for you. You tell it which mutation and which word, and it gives you the mutated form.

## Installation

You'll need [Rust](https://www.rust-lang.org/tools/install) installed.

```sh
cargo install --git https://github.com/jonesjacklewis/rustWelshMutations
```

## Usage

```sh
treiglad <MUTATION> <WORD>
```

| Mutation | Welsh name | Status |
|:---|:---|:---:|
| Soft | `meddal` | ✅ |
| Nasal | `trwynol` | Planned |
| Aspirate | `llaes` | Planned |

Run `treiglad --help` for all options.

## Soft mutation rules

| Original | Mutated | Example |
|:---:|:---:|:---|
| p | b | pen → ben |
| t | d | tad → dad |
| c | g | cath → gath |
| b | f | bara → fara |
| d | dd | dant → ddant |
| g | *(dropped)* | gardd → ardd |
| m | f | mam → fam |
| ll | l | llaw → law |
| rh | r | rhaw → raw |

Words starting with any other letter are left unchanged. That includes the Welsh digraphs `ch`, `dd`, `ph` and `th`, which look like they start with a mutable letter but don't mutate (*chwaer* stays *chwaer*).

A capital first letter is kept (*Caerdydd* → *Gaerdydd*).

## Limitations

`treiglad` applies a mutation to a single word. It doesn't decide *whether* a word should mutate, which depends on grammar and the words before it.

It also doesn't yet handle the known exceptions. For example, feminine singular nouns beginning with `ll` or `rh` don't mutate after the definite article *y* (*y llaw*, not *y law*).

## Development

```sh
cargo test     # run the tests
cargo clippy   # lint
cargo fmt      # format
```

## Licence

[MIT](LICENSE)
