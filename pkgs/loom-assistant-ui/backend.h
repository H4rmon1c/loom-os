#pragma once

#include <QObject>
#include <QProcess>
#include <QTimer>
#include <QVariantList>
#include <QVariantMap>

/// Read-only backend for the Loom Assistant QML shell.
///
/// It supports two honest modes:
///
/// * **Replay Lab**: runs the deterministic replay provider through a fixed,
///   argument-array `QProcess` invocation (no shell, no command strings) and
///   turns the validated machine-readable result into QML models. Scenario
///   selection maps a fixed index to a fixed packaged fixture path; user or
///   provider text can never become a filesystem path or a process argument.
/// * **System**: runs `loom-assistant-core observe <capability> --json` to
///   collect real read-only local diagnostics. A fixed action index maps to a
///   fixed compile-time allowlisted capability string; user or provider text
///   can never become a capability or a process argument.
class Backend : public QObject {
  Q_OBJECT
  Q_PROPERTY(bool busy READ busy NOTIFY busyChanged)
  Q_PROPERTY(QString errorMessage READ errorMessage NOTIFY errorChanged)
  Q_PROPERTY(QString providerName READ providerName NOTIFY resultChanged)
  Q_PROPERTY(QString terminalState READ terminalState NOTIFY resultChanged)
  Q_PROPERTY(QVariantList scenarioModel READ scenarioModel CONSTANT)
  Q_PROPERTY(QVariantList eventModel READ eventModel NOTIFY resultChanged)
  Q_PROPERTY(QVariantList capabilityModel READ capabilityModel CONSTANT)
  Q_PROPERTY(QString diagnosticStatus READ diagnosticStatus NOTIFY diagnosticChanged)
  Q_PROPERTY(QString diagnosticSummary READ diagnosticSummary NOTIFY diagnosticChanged)
  Q_PROPERTY(QString diagnosticCapability READ diagnosticCapability NOTIFY diagnosticChanged)
  Q_PROPERTY(QVariantList diagnosticFacts READ diagnosticFacts NOTIFY diagnosticChanged)
  Q_PROPERTY(bool diagnosticTruncated READ diagnosticTruncated NOTIFY diagnosticChanged)

public:
  explicit Backend(QObject *parent = nullptr);

  bool busy() const { return m_busy; }
  QString errorMessage() const { return m_error; }
  QString providerName() const { return m_provider; }
  QString terminalState() const { return m_terminalState; }
  QVariantList scenarioModel() const { return m_scenarios; }
  QVariantList eventModel() const { return m_events; }
  QVariantList capabilityModel() const { return m_capabilities; }
  QString diagnosticStatus() const { return m_diagnosticStatus; }
  QString diagnosticSummary() const { return m_diagnosticSummary; }
  QString diagnosticCapability() const { return m_diagnosticCapability; }
  QVariantList diagnosticFacts() const { return m_diagnosticFacts; }
  bool diagnosticTruncated() const { return m_diagnosticTruncated; }

  Q_INVOKABLE void runScenario(int index);
  Q_INVOKABLE QString scenarioFixture(int index) const;
  Q_INVOKABLE void runDiagnostic(int index);
  Q_INVOKABLE QString diagnosticCapabilityAt(int index) const;

  // Number of fixed diagnostic capabilities exposed to the System view.
  static constexpr int CAPABILITY_COUNT = 5;

  // Test hooks (production default is the fixed build-time store path).
  void setReplayBinary(const QString &path);
  void setCoreBinary(const QString &path);
  void setFixtureDir(const QString &dir);
  void setTimeoutMs(int ms);

signals:
  void busyChanged();
  void errorChanged();
  void resultChanged();
  void diagnosticChanged();

private:
  void onReplayFinished(int exitCode, QProcess::ExitStatus status);
  void onDiagnosticFinished(int exitCode, QProcess::ExitStatus status);
  void onProcessError(QProcess::ProcessError error);
  void onTimeout();
  void setError(const QString &message);
  void clearError();
  void finish();
  QString fixtureDir() const;
  bool parseReplayResult(const QByteArray &json);
  bool parseDiagnosticResult(const QByteArray &json);
  void clearDiagnostic();

  QProcess *m_process = nullptr;
  QTimer m_timeout;
  bool m_busy = false;
  QString m_error;
  QString m_provider;
  QString m_terminalState;
  QVariantList m_scenarios;
  QVariantList m_events;
  QVariantList m_capabilities;
  QString m_diagnosticStatus;
  QString m_diagnosticSummary;
  QString m_diagnosticCapability;
  QVariantList m_diagnosticFacts;
  bool m_diagnosticTruncated = false;
  QString m_replayBinary;
  QString m_coreBinary;
  QString m_fixtureDir;
  int m_timeoutMs = 15000;
  static constexpr int MAX_OUTPUT_BYTES = 64 * 1024;
  static constexpr int UI_SCHEMA_VERSION = 1;
  static constexpr int DIAGNOSTIC_SCHEMA_VERSION = 1;
};
