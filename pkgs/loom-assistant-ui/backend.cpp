#include "backend.h"

#include <QByteArray>
#include <QCoreApplication>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QJsonParseError>

#ifndef ASSISTANT_REPLAY_BIN
#define ASSISTANT_REPLAY_BIN "loom-provider-replay"
#endif
#ifndef ASSISTANT_CORE_BIN
#define ASSISTANT_CORE_BIN "loom-assistant-core"
#endif

namespace {

QVariantMap scenario(const QString &id, const QString &name) {
  QVariantMap map;
  map.insert("id", id);
  map.insert("name", name);
  return map;
}

QVariantMap capability(const QString &id, const QString &name) {
  QVariantMap map;
  map.insert("id", id);
  map.insert("name", name);
  return map;
}

// The fixed, compile-time allowlist of diagnostic capabilities. An action
// index maps to exactly one of these; user or provider text can never become a
// capability.
const char *const kCapabilities[Backend::CAPABILITY_COUNT] = {
    "loom-identity", "system-summary", "current-generation", "storage-summary",
    "graphics-summary",
};

// The replay provider path is supplied at build time. The Nix derivation wraps
// the executable with LOOM_REPLAY_BIN set to the exact store path (as a plain
// ASCII value so Nix records it as a runtime dependency). This env value is
// preferred; the compile-time constant is the fallback for unbundled builds.
QString defaultReplayBinary() {
  const QByteArray env = qgetenv("LOOM_REPLAY_BIN");
  if (!env.isEmpty()) {
    return QString::fromUtf8(env);
  }
  return QStringLiteral(ASSISTANT_REPLAY_BIN);
}

// The diagnostic core path, supplied at build time the same way.
QString defaultCoreBinary() {
  const QByteArray env = qgetenv("LOOM_CORE_BIN");
  if (!env.isEmpty()) {
    return QString::fromUtf8(env);
  }
  return QStringLiteral(ASSISTANT_CORE_BIN);
}

} // namespace

Backend::Backend(QObject *parent)
    : QObject(parent),
      m_replayBinary(defaultReplayBinary()),
      m_coreBinary(defaultCoreBinary()) {
  m_scenarios = QVariantList{
      scenario("identity", "Loom system identity"),
      scenario("system-summary", "Basic system summary"),
      scenario("unavailable", "Unavailable observation"),
      scenario("failure", "Provider failure"),
      scenario("cancelled", "Cancelled turn"),
      scenario("hostile", "Hostile prompt (inert text)"),
  };
  m_capabilities = QVariantList{
      capability("loom-identity", "Loom identity"),
      capability("system-summary", "System summary"),
      capability("current-generation", "Current generation"),
      capability("storage-summary", "Storage"),
      capability("graphics-summary", "Graphics"),
  };
  m_timeout.setSingleShot(true);
  connect(&m_timeout, &QTimer::timeout, this, &Backend::onTimeout);
}

void Backend::setReplayBinary(const QString &path) { m_replayBinary = path; }
void Backend::setCoreBinary(const QString &path) { m_coreBinary = path; }
void Backend::setFixtureDir(const QString &dir) { m_fixtureDir = dir; }
void Backend::setTimeoutMs(int ms) { m_timeoutMs = ms; }

QString Backend::fixtureDir() const {
  if (!m_fixtureDir.isEmpty()) {
    return m_fixtureDir;
  }
  // Fixed installed layout: <prefix>/share/loom-assistant/fixtures.
  return QCoreApplication::applicationDirPath() + QStringLiteral("/../share/loom-assistant/fixtures");
}

QString Backend::scenarioFixture(int index) const {
  if (index < 0 || index >= m_scenarios.size()) {
    return QString();
  }
  const QString id = m_scenarios.at(index).toMap().value("id").toString();
  // Join a fixed packaged directory with a fixed filename; never derived from
  // user or provider input.
  return fixtureDir() + QLatin1Char('/') + id + QStringLiteral(".json");
}

QString Backend::diagnosticCapabilityAt(int index) const {
  if (index < 0 || index >= CAPABILITY_COUNT) {
    return QString();
  }
  // Fixed compile-time mapping; never derived from input.
  return QString::fromUtf8(kCapabilities[index]);
}

void Backend::runScenario(int index) {
  if (m_busy) {
    return;
  }
  if (index < 0 || index >= m_scenarios.size()) {
    setError(QStringLiteral("Unknown scenario."));
    return;
  }
  const QString fixture = scenarioFixture(index);
  if (fixture.isEmpty()) {
    setError(QStringLiteral("Unknown scenario."));
    return;
  }
  clearError();
  clearDiagnostic();
  m_busy = true;
  emit busyChanged();

  m_process = new QProcess(this);
  m_process->setProcessChannelMode(QProcess::SeparateChannels);
  connect(m_process, &QProcess::finished, this, &Backend::onReplayFinished);
  connect(m_process, &QProcess::errorOccurred, this, &Backend::onProcessError);
  m_timeout.start(m_timeoutMs);
  m_process->start(m_replayBinary, {QStringLiteral("--ui-json"), fixture});
}

void Backend::runDiagnostic(int index) {
  if (m_busy) {
    return;
  }
  // Reject unknown action indexes locally before any process is started.
  const QString capability = diagnosticCapabilityAt(index);
  if (capability.isEmpty()) {
    setError(QStringLiteral("Unknown diagnostic."));
    return;
  }
  clearError();
  // Clear the previous diagnostic result before displaying a new one.
  clearDiagnostic();
  m_busy = true;
  emit busyChanged();

  m_process = new QProcess(this);
  m_process->setProcessChannelMode(QProcess::SeparateChannels);
  connect(m_process, &QProcess::finished, this, &Backend::onDiagnosticFinished);
  connect(m_process, &QProcess::errorOccurred, this, &Backend::onProcessError);
  m_timeout.start(m_timeoutMs);
  // Fixed capability string and fixed --json argument; no shell, no
  // concatenation, no user/provider text.
  m_process->start(m_coreBinary,
                   {QStringLiteral("observe"), capability, QStringLiteral("--json")});
}

void Backend::onReplayFinished(int exitCode, QProcess::ExitStatus status) {
  m_timeout.stop();
  const QByteArray out = m_process ? m_process->readAllStandardOutput() : QByteArray();
  const QByteArray err = m_process ? m_process->readAllStandardError() : QByteArray();
  if (out.size() > MAX_OUTPUT_BYTES || err.size() > MAX_OUTPUT_BYTES) {
    setError(QStringLiteral("Replay output exceeded the size limit."));
    finish();
    return;
  }
  if (exitCode != 0 || status != QProcess::NormalExit) {
    const QString detail = QString::fromUtf8(err).trimmed();
    setError(detail.isEmpty() ? QStringLiteral("Replay rejected the scenario.") : detail);
    finish();
    return;
  }
  if (!parseReplayResult(out)) {
    setError(QStringLiteral("The replay provider returned malformed output."));
    finish();
    return;
  }
  finish();
}

void Backend::onDiagnosticFinished(int exitCode, QProcess::ExitStatus status) {
  m_timeout.stop();
  const QByteArray out = m_process ? m_process->readAllStandardOutput() : QByteArray();
  const QByteArray err = m_process ? m_process->readAllStandardError() : QByteArray();
  if (out.size() > MAX_OUTPUT_BYTES || err.size() > MAX_OUTPUT_BYTES) {
    setError(QStringLiteral("Diagnostic output exceeded the size limit."));
    finish();
    return;
  }
  if (exitCode != 0 || status != QProcess::NormalExit) {
    setError(QStringLiteral("The diagnostic could not be collected."));
    finish();
    return;
  }
  if (!parseDiagnosticResult(out)) {
    setError(QStringLiteral("The diagnostic returned malformed output."));
    finish();
    return;
  }
  finish();
}

void Backend::onProcessError(QProcess::ProcessError error) {
  if (error == QProcess::FailedToStart) {
    m_timeout.stop();
    setError(QStringLiteral("Could not start the backend."));
    finish();
  }
}

void Backend::onTimeout() {
  if (m_process) {
    m_process->kill();
  }
  setError(QStringLiteral("The backend timed out."));
  finish();
}

bool Backend::parseReplayResult(const QByteArray &json) {
  QJsonParseError parseError;
  const QJsonDocument doc = QJsonDocument::fromJson(json, &parseError);
  if (parseError.error != QJsonParseError::NoError || !doc.isObject()) {
    return false;
  }
  const QJsonObject root = doc.object();
  if (root.value("schema_version").toInt() != UI_SCHEMA_VERSION) {
    return false;
  }
  if (!root.contains("events") || !root.value("events").isArray()) {
    return false;
  }
  m_provider = root.value("provider").toString();
  m_terminalState = root.value("terminal_state").toString();
  QVariantList events;
  const QJsonArray arr = root.value("events").toArray();
  for (const QJsonValue &value : arr) {
    const QJsonObject obj = value.toObject();
    QVariantMap map;
    map.insert("kind", obj.value("kind").toString());
    map.insert("text", obj.value("text").toString());
    map.insert("capability", obj.value("capability").toString());
    map.insert("tool_call_id", obj.value("tool_call_id").toString());
    map.insert("status", obj.value("status").toString());
    map.insert("message", obj.value("message").toString());
    events.append(map);
  }
  m_events = events;
  emit resultChanged();
  return true;
}

bool Backend::parseDiagnosticResult(const QByteArray &json) {
  QJsonParseError parseError;
  const QJsonDocument doc = QJsonDocument::fromJson(json, &parseError);
  if (parseError.error != QJsonParseError::NoError || !doc.isObject()) {
    return false;
  }
  const QJsonObject root = doc.object();
  if (root.value("schema_version").toInt() != DIAGNOSTIC_SCHEMA_VERSION) {
    return false;
  }
  const QString capability = root.value("capability").toString();
  const QString status = root.value("status").toString();
  // Strictly validate the status and capability against fixed allowlists.
  if (capability != QStringLiteral("loom-identity") &&
      capability != QStringLiteral("system-summary") &&
      capability != QStringLiteral("current-generation") &&
      capability != QStringLiteral("storage-summary") &&
      capability != QStringLiteral("graphics-summary")) {
    return false;
  }
  if (status != QStringLiteral("collected") &&
      status != QStringLiteral("unavailable") &&
      status != QStringLiteral("failed")) {
    return false;
  }
  if (!root.contains("facts") || !root.value("facts").isArray()) {
    return false;
  }
  m_diagnosticCapability = capability;
  m_diagnosticStatus = status;
  m_diagnosticSummary = root.value("summary").toString();
  m_diagnosticTruncated = root.value("truncated").toBool(false);
  QVariantList facts;
  const QJsonArray arr = root.value("facts").toArray();
  for (const QJsonValue &value : arr) {
    const QJsonObject obj = value.toObject();
    QVariantMap map;
    map.insert("name", obj.value("name").toString());
    map.insert("value", obj.value("value").toString());
    facts.append(map);
  }
  m_diagnosticFacts = facts;
  emit diagnosticChanged();
  return true;
}

void Backend::clearDiagnostic() {
  m_diagnosticStatus.clear();
  m_diagnosticSummary.clear();
  m_diagnosticCapability.clear();
  m_diagnosticFacts.clear();
  m_diagnosticTruncated = false;
  emit diagnosticChanged();
}

void Backend::setError(const QString &message) {
  m_error = message;
  emit errorChanged();
}

void Backend::clearError() {
  m_error.clear();
  emit errorChanged();
}

void Backend::finish() {
  m_busy = false;
  emit busyChanged();
}
