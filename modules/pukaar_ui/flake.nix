{
  description = "Pukaar: issue tracker, private chat and meetings for your community";

  nixConfig = {
    extra-substituters = [ "https://cache.nix.logos.co/public" ];
    extra-trusted-public-keys = [ "public:l4HrXgL4nw246+LBh2SOJyhz64BoGegOYLheT/iIAPU=" ];
  };

  inputs = {
    logos-module-builder.url = "github:logos-co/logos-module-builder/0.3.1";
    # Locked to the sibling checkout in Step 5 with --override-input.
    pukaar_core = {
      url = "path:../pukaar_core";
      inputs.logos-module-builder.follows = "logos-module-builder";
    };
  };

  # mkLogosQmlModule ships only the entry QML and the icon when "view" sits at the module root, so the
  # scripts Main.qml imports (src/*.js), the first-run photo and its headline font (OFL, licence in the file's metadata)
  # are added to the module output, and the lgx packages are rebuilt from it.
  outputs = inputs@{ logos-module-builder, ... }:
    let
      m = logos-module-builder.lib.mkLogosQmlModule {
        src = ./.;
        configFile = ./metadata.json;
        flakeInputs = inputs;
      };
      b = logos-module-builder.inputs;
      withJs = c: (c.overrideAttrs (o: {
        buildCommand = o.buildCommand + ''
          mkdir -p $out/lib/src/images $out/lib/src/fonts
          cp ${./src/demo.js} $out/lib/src/demo.js
          cp ${./src/tour.js} $out/lib/src/tour.js
          cp ${./src/images/courtyard-dusk-young.jpg} $out/lib/src/images/courtyard-dusk-young.jpg
          cp ${./src/images/home-tap-morning.jpg} $out/lib/src/images/home-tap-morning.jpg
          cp ${./src/images/home-tap-dusk.jpg} $out/lib/src/images/home-tap-dusk.jpg
          cp ${./src/fonts/InstrumentSerif-Regular.ttf} $out/lib/src/fonts/InstrumentSerif-Regular.ttf
        '';
      })) // { inherit (c) src version lgxAssets; };
    in m // {
      packages = builtins.mapAttrs (system: p: let c = withJs p.default; in p // {
        default = c;
        lgx = b.nix-bundle-lgx.bundlers.${system}.default c;
        lgx-portable = b.nix-bundle-lgx.bundlers.${system}.portable c;
        install = b.nix-bundle-logos-module-install.bundlers.${system}.dev c;
        install-portable = b.nix-bundle-logos-module-install.bundlers.${system}.portable c;
      }) m.packages;
    };
}
