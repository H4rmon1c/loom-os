{
  lib,
  stdenv,
  cmake,
  ninja,
  pkg-config,
  qt6,
  flatpak,
  kdePackages,
}:
stdenv.mkDerivation {
  pname = "loom-welcome";
  version = lib.strings.trim (builtins.readFile ../../VERSION);
  src = ./.;
  nativeBuildInputs = [
    cmake
    ninja
    pkg-config
    qt6.wrapQtAppsHook
  ];
  buildInputs = [
    qt6.qtbase
    qt6.qtdeclarative
  ];
  cmakeFlags = [
    "-DLOOM_VERSION=${lib.strings.trim (builtins.readFile ../../VERSION)}"
    "-DFLATPAK_BIN=${flatpak}/bin/flatpak"
    "-DSYSTEM_SETTINGS_BIN=${kdePackages.systemsettings}/bin/systemsettings"
    "-DDISCOVER_BIN=${kdePackages.discover}/bin/plasma-discover"
    "-DLOOM_LOGO=${../../assets/loom-logo.svg}"
  ];
  meta = {
    description = "First-run onboarding for Loom";
    license = lib.licenses.mit;
    platforms = lib.platforms.linux;
    mainProgram = "loom-welcome";
  };
}
