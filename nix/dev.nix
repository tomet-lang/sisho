{
  pkgs,
  mkShell,
  fenix,
  tomet,
  tomet-convert,
  tomet-lsp,
  twrit,
  catasto,
  tetch,
  sisho-board,
  sisho-desk,
  sisho-audit,
  sisho-history,
  sisho-release,
  ...
}:
let
  rustToolchain = fenix.combine [
    (fenix.stable.withComponents [
      "cargo"
      "clippy"
      "rustc"
      "rust-src"
      "rustfmt"
      "rust-analyzer"
    ])
  ];
in
mkShell {
  buildInputs = with pkgs; [
    tomet
    tomet-convert
    tomet-lsp
    twrit
    catasto
    tetch
    sisho-audit
    sisho-board
    sisho-desk
    sisho-history
    sisho-release

    just

    #= Build
    pkg-config

    #= Rust
    rustToolchain
    cargo-edit
    cargo-outdated
    cargo-nextest
  ];

  shellHook = ''
    echo "🦀📚 Rust Tomet"
  '';
}
