<!-- Generated from tmtroot/readme.tmt. Edit that, then `tomet export .`. -->

# Sisho

Orchestrator CLI for the Tomet ecosystem: one entry point over `tomet`, `twrit`, `catasto`, `tetch` and `tandr`.

## Overview

`sisho` (司書, "librarian") keeps the whole project in order. It does not replace the tools it calls: `tomet` stays the language core, `twrit` enforces a repository's written rules, and `tandr` searches and rewrites structure. `sisho` runs them together.

It has no manifest of its own. Each tool already carries its own, and a need for more is a sign of a design mistake.

The design memo is [tmtroot/dev/design.tmt](tmtroot/dev/design.tmt).

## Usage

```bash
sisho check [path]   # verify without writing; steps run at the same time
sisho fix [path]     # regenerate, export, format; steps run one after another
sisho convert <path|-> --to F | --from F   # one document, standard input or a directory, to or from Tomet (tomet-convert converts)
sisho serve <file>         # a document as HTML over HTTP on 127.0.0.1, rendered again per request
sisho board [path]         # interactive board (extension): project health, checks, links, extension panes
sisho desk [path]          # interactive desk (extension): migrate Markdown, edit metadata, search structure
sisho --list [--all] [-v] [--json]  # list installed extensions found on PATH (-l)
sisho --allow <target>     # allow an extension binary in the trust database (--deny, --untrust)
sisho <tool> ...     # run a tool with the rest of the command line, unchanged
sisho catasto <command>   # a shared file taken and kept where a manifest says (init, add, list, sync, ...)
sisho tetch <command>     # external command cache producer and drift checker (check, sync, allow, ...)
```

Both take `--json`, and `check` and `fix` take `--verbose` to show the output of steps that passed too. One failing step does not stop the others. A tool that is not installed counts as a failure.

`check` runs `tomet check`, `tomet format --check`, `tomet-convert --check`, `twrit check`, `catasto check` and `tetch check`: the gate each repository's `docs-check` spelled out by hand. `fix` runs `twrit check --fix`, `tomet-convert` (which writes what the documents declare) and `tomet format -i`, in that order. `catasto check` has nothing to check where there is no `catasto.ctmt`, and `tetch check` exits 0 when there is no `$cache.command` / `::cache` entry (never running external commands), so `check` needs no condition for either; `fix` does not run `catasto sync` (it reaches the network and puts a managed file back to what `catasto.lock` says) or `tetch sync` (it executes external commands), which are left to `sisho catasto sync` and `sisho tetch sync`. `check-links` is not part of either: it is a command of its own.

`sisho` needs `tomet` 0.5.0 (the first with `check-links` again, and conversions that take a directory), `twrit` 0.2.0, the version that gave `--version` its meaning, `catasto` 0.1.0, and `tetch` 0.1.0, and reads `--version` of each to know. A tool that is older, or that cannot say its version, is a failed step called `<tool> version` first in the report, which says to update it. `check` goes on with the rest, since it only reads. `fix` writes nothing and exits 1, since it would have an older tool rewrite files. A tool that is not installed is reported by its own steps. Nothing here depends on how the tools were installed.

What belongs to the language stays in `tomet`, which `sisho` reaches with `sisho tomet ...`: `sisho tomet new` makes a document from a blueprint, `sisho tomet refactor` migrates old spellings, `sisho tomet check-links` looks for links that point at nothing (it keeps a cache outside the vault). It is not a step of `check` yet: `tomet` has broken links to clean up first.

Exit codes of `check` and `fix`: 0 when every step passed, 1 when any did not, 2 when `sisho` itself could not do its job (for example a usage error).

Commands that work on the vault itself, like `convert` and `serve`, exit 0 on success and 1 when they could not do what was asked, as `tomet` does; a usage error is 2.

The behaviour of `serve`, which moved here from `tomet`, is written down under `tmtroot/spec/cli/`.

When the reader of the output goes away early (`sisho --list | head`), `sisho` ends quietly with 141, which is 128 plus `SIGPIPE`, as a shell reports it.

`sisho <tool> ...` is a pass-through: the tool gets the terminal and everything after its name, flags included, and its exit code becomes `sisho`'s. A tool that is not installed exits 127, one that cannot be started 126, one ended by a signal 128 plus the signal, as `env` does.

`sisho shelf ...` is the same pass-through to `tomet-shelf`, which builds and serves a site from a vault: `sisho shelf build`, `sisho shelf serve`. The word is the role and the program keeps its own name. `shelf` takes no part in `check` or `fix`.

An extension is a program named `sisho-<word>` on `PATH` (`sisho-<word>.exe` on Windows), run as `sisho <word> ...`. `sisho` gates extension execution through the machine-local trust database `sisho/trust.json` under `$XDG_DATA_HOME` (otherwise `%LOCALAPPDATA%` on Windows, `~/.local/share` elsewhere), keyed by each executable's canonical path: newly discovered extensions start as `untrusted` and are refused with exit code 126 until explicitly allowed with `sisho --allow <word>` (or blocked with `sisho --deny <word>` and reset with `sisho --untrust <word>`). Once allowed, `sisho <word> ...` is the same pass-through: `sisho` hands over the terminal, forwards all arguments and flags, and takes its exit code. Built-in commands and known tools always take precedence over an extension of the same name. An unknown word with no matching extension on `PATH` exits 2. `sisho --list` (or `-l`) lists all installed extensions found on `PATH` with their trust status (`--all` includes shadowed duplicates, `-v` queries metadata from allowed extensions, and `--json` emits machine-readable JSON). The contract is written down under [tmtroot/spec/cli/extension.tmt](tmtroot/spec/cli/extension.tmt).

## Taking a shared file

A vocabulary, a schema, a license text: a file several repositories share and none of them should edit by hand. `catasto` keeps such files where `catasto.ctmt` says, each pinned to a commit and a SHA-256, and `sisho` runs it with the other tools. Through `sisho` the whole of it is:

```bash
sisho catasto init
sisho catasto upstream add vocabularies https://github.com/tomet-lang/vocabularies.git --root vocabularies
sisho catasto add tmtroot/schema/writ@1.0.0.vocabulary.tmt \
    --upstream vocabularies writ/writ@1.0.0.vocabulary.tmt
sisho check
```

`init` creates the manifest, `upstream add` names the repository, and `add` declares one file, fetches it and locks it; `sisho check` is green when it is as locked. Commit `catasto.ctmt`, `catasto.lock` and the file.

Afterwards, `sisho check` fails when a managed file was edited, went missing or was never locked, and `catasto`'s own line under the failing step names the command (written there as `catasto sync`, which through `sisho` is `sisho catasto sync`): it puts the file back; `sisho catasto sync --update --only FILE` takes the newer version of one file, `sisho catasto list` shows what is managed and how each file stands, and `sisho catasto remove FILE` stops managing one. `sisho fix` leaves all of that alone, since `sync` can reach the network and restores a file someone may have been editing on purpose.

`catasto` is the tool's own reference: `sisho catasto --help`, and the manifest syntax in its readme. `sisho` adds nothing to it and reads nothing from it but the exit code of `check`.

## With Nix

Nothing in `sisho` needs Nix: it finds `tomet` and `twrit` on `PATH`, however they got there. For those who do use Nix, the flake brings the tools, so a repository imports `sisho` and nothing else for them:

```nix
inputs.sisho.url = "github:tomet-lang/sisho";

# in a dev shell:
packages = [ sisho.packages.${system}.toolchain ];   # tomet, tomet-convert, tomet-lsp, tomet-shelf, twrit, catasto, tetch, sisho, sisho-audit and sisho-release
```

Packages are `sisho`, `tomet`, `tomet-convert`, `tomet-lsp`, `twrit`, `catasto`, `tetch`, `tomet-shelf`, `sisho-board`, `sisho-desk`, `sisho-audit` and `sisho-release`:

- `starter`: `tomet`, `tomet-convert`, `sisho`, `sisho-board` and `sisho-desk` (trying Tomet / PKM workflows).
- `toolchain`: `tomet`, `tomet-convert`, `tomet-lsp`, `tomet-shelf`, `twrit`, `catasto`, `tetch`, `sisho`, `sisho-audit` and `sisho-release` (Tomet ecosystem repositories and CI).
- `full`: all packages (`starter` + `toolchain`).

To choose your own set, as with fenix:

```nix
sisho.legacyPackages.${system}.combine [
  sisho.packages.${system}.toolchain
  sisho.packages.${system}.tomet-shelf
]
```

Each tool is built as its own flake builds it, so the binary cache of `tomet` serves them. The versions that go together are the ones `sisho`'s `flake.lock` pins; `nix flake update sisho` moves them all at once.

## Workspace Layout

- `app` (`sisho-cli`) -- Main CLI binary (`sisho`). Layer 2.
- `crates/sisho-tools` (`sisho-tools`) -- What `sisho` knows about `tomet`, `twrit`, `catasto`, `tetch` and `tandr`. Layer 1.
- `crates/sisho-serve` (`sisho-serve`) -- `serve` (it runs `tomet-convert --to html` for each request), kept apart so the HTTP stack stays out of other builds. Layer 1.
- `crates/sisho-run` (`sisho-run`) -- Runs external commands and collects outcomes. The only crate that starts a process. Layer 0.
- `crates/sisho-sdk` (`sisho-sdk`) -- What is particular to `sisho` for extension developers: metadata disclosure (`--sisho-extension-info`), configuration and data directories, and the tool-switcher handoff. Layer 0.

## Building and Testing

### Build workspace

```bash
cargo build
```

### Run tests

```bash
cargo test --workspace
```

