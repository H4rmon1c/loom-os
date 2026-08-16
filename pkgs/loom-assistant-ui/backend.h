#pragma once

#include <QObject>
#include <QProcess>
#include <QTimer>
#include <QVariantList>
#include <QVariantMap>

/// Read-only backend for the Loom Assistant QML shell.
///
/// It runs the deterministic replay provider through a fixed, argument-array
/// QProcess invocation (no shell, no command strings) and turns the validated
/// machine-readable result into QML models. Scenario selection maps a fixed
/// index to a fixed packaged fixture path; user or provider text can never
/// become a filesystem path or a process argument.
class Backend : public QObject {
  Q_OBJECT
  Q_PROPERTY(bool busy READ busy NOTIFY busyChanged)
  Q_PROPERTY(QString errorMessage READ errorMessage NOTIFY errorChanged)
  Q_PROPERTY(QString providerName READ providerName NOTIFY resultChanged)
  Q_PROPERTY(QString terminalState READ terminalState NOTIFY resultChanged)
  Q_PROPERTY(QVariantList scenarioModel READ scenarioModel CONSTANT)
  Q_PROPERTY(QVariantList eventModel READ eventModel NOTIFY resultChanged)

public:
  explicit Backend(QObject *parent = nullptr);

  bool busy() const { return m_busy; }
  QString errorMessage() const { return m_error; }
  QString providerName() const { return m_provider; }
  QString terminalState() const { return m_terminalState; }
  QVariantList scenarioModel() const { return m_scenarios; }
  QVariantList eventModel() const { return m_events; }

  Q_INVOKABLE void runScenario(int index);
  Q_INVOKABLE QString scenarioFixture(int index) const;

  // Test hooks (production default is the fixed build-time store path).
  void setReplayBinary(const QString &path);
  void setFixtureDir(const QString &dir);
  void setTimeoutMs(int ms);

signals:
  void busyChanged();
  void errorChanged();
  void resultChanged();

private:
  void onFinished(int exitCode, QProcess::ExitStatus status);
  void onError(QProcess::ProcessError error);
  void onTimeout();
  void setError(const QString &message);
  void clearError();
  void finish();
  QString fixtureDir() const;
  bool parseResult(const QByteArray &json);

  QProcess *m_process = nullptr;
  QTimer m_timeout;
  bool m_busy = false;
  QString m_error;
  QString m_provider;
  QString m_terminalState;
  QVariantList m_scenarios;
  QVariantList m_events;
  QString m_replayBinary;
  QString m_fixtureDir;
  int m_timeoutMs = 15000;
  static constexpr int MAX_OUTPUT_BYTES = 64 * 1024;
  static constexpr int UI_SCHEMA_VERSION = 1;
};
