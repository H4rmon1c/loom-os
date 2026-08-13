{ stdenvNoCC, lib }:
stdenvNoCC.mkDerivation {
  pname = "loom-branding";
  version = lib.strings.trim (builtins.readFile ../../VERSION);
  src = ../../assets;
  installPhase = ''
    runHook preInstall
    mkdir -p $out/share/loom
    cp $src/loom-wallpaper.svg $out/share/loom/wallpaper.svg
    cp $src/loom-logo.svg $out/share/loom/logo.svg
    runHook postInstall
  '';
  meta = {
    description = "Original Loom branding assets";
    license = lib.licenses.cc-by-40;
    platforms = lib.platforms.all;
  };
}
