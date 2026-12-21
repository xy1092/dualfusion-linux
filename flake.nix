{
  description = "DualFusion Linux development environment";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";

  outputs =
    { nixpkgs, ... }:
    let
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
    in
    {
      formatter.x86_64-linux = pkgs.nixfmt;
      # T01 placeholder until the daemon and packaging tasks land.
      packages.x86_64-linux.default = pkgs.cargo;
      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = with pkgs; [
          rustc
          cargo
          clippy
          rustfmt
          pkg-config
          clang
          pipewire
          libopus
          udev
          libxkbcommon
          wayland
          nodejs
          pnpm
          nixfmt
        ];
      };
    };
}
