# Defines all devShells for the flake
{ pkgs }:
let
  rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ../rust-toolchain.toml;
  rustPlatform = pkgs.makeRustPlatform {
    cargo = rustToolchain;
    rustc = rustToolchain;
  };
  dotnet = (
    with pkgs.dotnetCorePackages;
    # We will combine the two latest dotnet SDKs to give all tools time to
    # upgrade
    combinePackages [
      sdk_9_0
    ]
  );
in
{
  default = pkgs.mkShell {
    # These programs be available to the dev shell
    buildInputs =
      (with pkgs; [
        bacon
        cargo-deny
        cargo-expand
        cargo-watch
        cargo-zigbuild
        dotnet
        mdbook
        mdbook-mermaid
        nixpkgs-fmt
        roslyn-ls
        zig
      ])
      ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isDarwin [
        pkgs.libiconv
      ]
      ++ [
        rustToolchain
        rustPlatform.bindgenHook
        # Fixes https://github.com/rust-cross/cargo-zigbuild/issues/343#issuecomment-2957759839
        pkgs.pkgsCross.mingw-msvcrt-x86_64.buildPackages.bintools
      ];

    # Rust needs MinGW's synchronization import library when linking with Zig.
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS =
      "-Lnative=${pkgs.pkgsCross.mingw-msvcrt-x86_64.windows.mingw_w64}/lib";

    # Hook the shell to set custom env vars
    shellHook = "";
  };
}
