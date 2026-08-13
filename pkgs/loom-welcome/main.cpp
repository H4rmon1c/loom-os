#include <QGuiApplication>
#include <QProcess>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QSettings>
#include <QStandardPaths>

class Backend : public QObject {
  Q_OBJECT
  Q_PROPERTY(QString version READ version CONSTANT)
  Q_PROPERTY(bool eligible READ eligible NOTIFY stateChanged)
  Q_PROPERTY(bool flathubEnabled READ flathubEnabled NOTIFY flathubChanged)
public:
  QString version() const { return QStringLiteral(LOOM_VERSION); }
  bool eligible() const { return !settings().value("welcome/finished", false).toBool() && settings().value("welcome/autostart", true).toBool(); }
  bool flathubEnabled() const { return run(FLATPAK_BIN, {"remotes", "--user", "--columns=name"}).split('\n').contains("flathub"); }
  Q_INVOKABLE void openSettings() { QProcess::startDetached(SYSTEM_SETTINGS_BIN, {}); }
  Q_INVOKABLE void openDiscover() { QProcess::startDetached(DISCOVER_BIN, {}); }
  Q_INVOKABLE QString enableFlathub() {
    const QString output = run(FLATPAK_BIN, {"remote-add", "--user", "--if-not-exists", "flathub", "https://dl.flathub.org/repo/flathub.flatpakrepo"});
    emit flathubChanged();
    return flathubEnabled() ? "Flathub is enabled for this user." : (output.isEmpty() ? "Flatpak could not enable Flathub." : output);
  }
  Q_INVOKABLE void finish(bool showAgain) { auto s = settings(); s.setValue("welcome/finished", true); s.setValue("welcome/autostart", showAgain); emit stateChanged(); }
private:
  QSettings settings() const { return QSettings(QStandardPaths::writableLocation(QStandardPaths::AppConfigLocation) + "/state.ini", QSettings::IniFormat); }
  QString run(const QString &program, const QStringList &args) const { QProcess p; p.start(program, args); if (!p.waitForFinished(30000)) return "Flatpak did not respond. Check your network connection."; return QString::fromUtf8(p.readAllStandardError() + p.readAllStandardOutput()).trimmed(); }
signals:
  void stateChanged();
  void flathubChanged();
};
int main(int argc, char *argv[]) { QGuiApplication app(argc, argv); Backend backend; if (app.arguments().contains("--autostart") && !backend.eligible()) return 0; QQmlApplicationEngine engine; engine.rootContext()->setContextProperty("backend", &backend); engine.loadFromModule("Loom.Welcome", "Main"); if (engine.rootObjects().isEmpty()) return 1; return app.exec(); }
#include "main.moc"
