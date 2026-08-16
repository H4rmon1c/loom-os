{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) mkEnableOption mkIf;
  cfg = config.loom.assistant;
  loomAssistant = pkgs.callPackage ../pkgs/loom-assistant-ui {
    loomProviderReplay = pkgs.callPackage ../pkgs/loom-assistant-core {
      package = "loom-provider-replay";
    };
  };
in
{
  options.loom.assistant.enable = mkEnableOption "the Loom graphical assistant (read-only replay mode)";

  config = mkIf cfg.enable {
    # The graphical assistant is a desktop application launched from the Plasma
    # launcher. It is deliberately not autostarted and adds no system service,
    # socket, root helper, or network listener. The deterministic replay
    # provider is installed alongside so the fixed demonstration scenarios are
    # available on PATH.
    environment.systemPackages = [
      loomAssistant
      (pkgs.callPackage ../pkgs/loom-assistant-core { package = "loom-provider-replay"; })
    ];

    assertions = [
      {
        assertion = config.loom.desktop.enable;
        message = "loom.assistant.enable requires loom.desktop.enable";
      }
    ];
  };
}
