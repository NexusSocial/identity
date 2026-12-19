# Maps to the appropriate flake inputs based on the `system`.
{ inputs-raw, system }:
let
  isDarwin = system == "aarch64-darwin";
in
{
  inherit (inputs-raw) rust-overlay nixos-generators home-manager deploy-rs;
  self = inputs-raw.self;
  nixpkgs = if isDarwin then inputs-raw.nixpkgs-26_11 else inputs-raw.nixos-26_11;
  nixpkgs-unstable = if isDarwin then inputs-raw.nixpkgs-unstable else inputs-raw.nixos-unstable;
}
