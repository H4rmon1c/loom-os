{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) mkEnableOption mkIf;
  cfg = config.loom.assistant;
  loomAssistantCore = pkgs.callPackage ../pkgs/loom-assistant-core { };
  loomProviderReplay = pkgs.callPackage ../pkgs/loom-assistant-core {
    package = "loom-provider-replay";
  };
  loomAssistant = pkgs.callPackage ../pkgs/loom-assistant-ui {
    inherit loomProviderReplay loomAssistantCore;
  };
in
{
  options.loom.assistant.enable = mkEnableOption "the Loom graphical assistant (read-only diagnostics and replay)";

  config = mkIf cfg.enable {
    # The graphical assistant is a desktop application launched from the Plasma
    # launcher. It is deliberately not autostarted and adds no system service,
    # socket, root helper, or network listener. The deterministic replay
    # provider and the read-only diagnostic core are installed alongside so the
    # fixed demonstration scenarios and fixed local observations are available.
    environment.systemPackages = [
      loomAssistant
      loomProviderReplay
      loomAssistantCore
    ];

    assertions = [
      {
        assertion = config.loom.desktop.enable;
        message = "loom.assistant.enable requires loom.desktop.enable";
      }
    ];
  };
}
