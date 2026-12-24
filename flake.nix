{
  description = "Fleet Management — Rust + SvelteKit + Tailwind + Bend reproducible dev/CI environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
      in
      {
        devShells.default = pkgs.mkShell {
          name = "fleet-management";
          buildInputs = with pkgs; [
            rustc
            cargo
            clippy
            rustfmt
            pkg-config
            openssl
            sqlx-cli
            nodejs_22
            bun
            postgresql_16
            natscli
            curl
            jq
          ];

          RUST_BACKTRACE = "1";
          shellHook = ''
            echo "Fleet Management Nix shell ready (Rust + Node 22 + Bun + Postgres 16 + NATS CLI)."
          '';
        };
      }
    );
}
