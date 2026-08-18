{
  lib,
  stdenv,
  cmake,
  ninja,
  pkg-config,
  qt6,
  makeWrapper,
  loomProviderReplay,
  loomAssistantCore,
}:
stdenv.mkDerivation {
  pname = "loom-assistant";
  version = lib.strings.trim (builtins.readFile ../../VERSION);
  src = ./.;
  nativeBuildInputs = [
    cmake
    ninja
    pkg-config
    qt6.wrapQtAppsHook
    makeWrapper
  ];
  buildInputs = [
    qt6.qtbase
    qt6.qtdeclarative
  ];
  cmakeFlags = [
    # The exact Nix store path to the deterministic replay provider.
    "-DASSISTANT_REPLAY_BIN=${loomProviderReplay}/bin/loom-provider-replay"
    # The exact Nix store path to the read-only diagnostic core.
    "-DASSISTANT_CORE_BIN=${loomAssistantCore}/bin/loom-assistant-core"
    "-DLOOM_LOGO=${../../assets/loom-logo.svg}"
  ];
  postFixup = ''
    # Set the replay provider path as a plain-ASCII environment variable in the
    # wrapper so Nix records the store path as a runtime dependency (Qt stores
    # QStringLiteral values as UTF-16, which Nix's reference scanner misses).
    wrapProgram "$out/bin/loom-assistant" \
      --set LOOM_REPLAY_BIN "${loomProviderReplay}/bin/loom-provider-replay" \
      --set LOOM_CORE_BIN "${loomAssistantCore}/bin/loom-assistant-core"
  '';
  # Run the QtTest backend unit tests (headless) as part of the build.
  doCheck = true;
  checkPhase = ''
    runHook preCheck
    QT_QPA_PLATFORM=offscreen ctest --output-on-failure
    runHook postCheck
  '';
  meta = {
    description = "Read-only replay-mode assistant shell for Loom";
    longDescription = ''
      Loom Assistant is a native Qt 6 / QML graphical shell with two honest
      modes. System mode runs the read-only loom-assistant-core diagnostics
      against fixed local sources (no model, no network, no mutation). Replay
      Lab runs deterministic demonstration scenarios through the
      loom-provider-replay validator. It is fully offline and read-only: no
      model is connected, no network provider is used, and no system changes
      can be made.
    '';
    license = lib.licenses.mit;
    platforms = lib.platforms.linux;
    mainProgram = "loom-assistant";
  };
}
