{
  description = "Sisho - Orchestrator CLI for the Tomet ecosystem";

  nixConfig = {
    extra-substituters = [ "https://tomet.cachix.org" ];
    extra-trusted-public-keys = [ "tomet.cachix.org-1:9c/iO8Tb6YOM+3r55t12W3fOJK+66itPEaIe8Rs9MDw=" ];
  };

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    # --- Rust ---
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane = {
      url = "github:ipetkov/crane";
    };

    # --- Tools ---
    tomet = {
      url = "github:tomet-lang/tomet/v0.6.0";
      inputs.twrit.follows = "";
      inputs.tomet-shelf.follows = "";
      inputs.catasto.follows = "";
      inputs.sisho.follows = "";
    };
    tomet-convert = {
      url = "github:tomet-lang/tomet-convert/v0.1.1";
      inputs.tomet.follows = "";
      inputs.twrit.follows = "";
      inputs.catasto.follows = "";
      inputs.sisho.follows = "";
    };
    editors = {
      url = "github:tomet-lang/editors/v0.5.1";
      inputs.tomet.follows = "";
      inputs.twrit.follows = "";
      inputs.catasto.follows = "";
      inputs.sisho.follows = "";
    };
    twrit = {
      url = "github:tomet-lang/twrit/v0.5.0";
      inputs.tomet.follows = "";
      inputs.tomet-shelf.follows = "";
      inputs.catasto.follows = "";
      inputs.sisho.follows = "";
    };
    tomet-shelf = {
      url = "github:tomet-lang/tomet-shelf/v0.1.1";
      inputs.tomet.follows = "";
      inputs.twrit.follows = "";
      inputs.catasto.follows = "";
      inputs.sisho.follows = "";
    };
    sisho-board = {
      url = "github:tomet-lang/sisho-board/v0.1.1";
      inputs.tomet.follows = "";
      inputs.twrit.follows = "";
      inputs.catasto.follows = "";
      inputs.sisho.follows = "";
    };
    sisho-desk = {
      url = "github:tomet-lang/sisho-desk/v0.1.1";
      inputs.tomet.follows = "";
      inputs.twrit.follows = "";
      inputs.catasto.follows = "";
      inputs.sisho.follows = "";
    };
    sisho-audit = {
      url = "github:tomet-lang/sisho-audit/v0.1.1";
      inputs.tomet.follows = "";
      inputs.twrit.follows = "";
      inputs.catasto.follows = "";
      inputs.sisho.follows = "";
    };
    sisho-history = {
      url = "github:tomet-lang/sisho-history/v0.1.1";
      inputs.tomet.follows = "";
      inputs.twrit.follows = "";
      inputs.catasto.follows = "";
      inputs.sisho.follows = "";
    };
    sisho-release = {
      url = "github:tomet-lang/sisho-release/v0.2.0";
      inputs.tomet.follows = "";
      inputs.twrit.follows = "";
      inputs.catasto.follows = "";
      inputs.sisho.follows = "";
    };
    catasto = {
      url = "github:tomet-lang/fs-catasto/v0.2.0";
      inputs.tomet.follows = "";
      inputs.twrit.follows = "";
      inputs.tomet-shelf.follows = "";
      inputs.sisho.follows = "";
    };
    tetch = {
      url = "github:tomet-lang/tetch/v0.1.2";
      inputs.sisho.follows = "";
      inputs.tomet.follows = "";
      inputs.twrit.follows = "";
      inputs.tomet-shelf.follows = "";
    };
  };

  outputs = inputs: import ./nix inputs;
}
