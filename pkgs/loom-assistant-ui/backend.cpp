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

namespace {
QVariantMap scenario(const QString &id, const QString &name) {
  QVariantMap map;
  map.insert("id", id);
  map.insert("name", name);
  return map;
}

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
} // namespace

Backend::Backend(QObject *parent) : QObject(parent), m_replayBinary(defaultReplayBinary()) {
  m_scenarios = QVariantList{
      scenario("identity", "Loom system identity"),
      scenario("system-summary", "Basic system summary"),
      scenario("unavailable", "Unavailable observation"),
      scenario("failure", "Provider failure"),
      scenario("cancelled", "Cancelled turn"),
      scenario("hostile", "Hostile prompt (inert text)"),
  };
  m_timeout.setSingleShot(true);
  connect(&m_timeout, &QTimer::timeout, this, &Backend::onTimeout);
}

void Backend::setReplayBinary(const QString &path) { m_replayBinary = path; }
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
  m_busy = true;
  emit busyChanged();

  m_process = new QProcess(this);
  m_process->setProcessChannelMode(QProcess::SeparateChannels);
  connect(m_process, &QProcess::finished, this, &Backend::onFinished);
  connect(m_process, &QProcess::errorOccurred, this, &Backend::onError);
  m_timeout.start(m_timeoutMs);
  m_process->start(m_replayBinary, {QStringLiteral("--ui-json"), fixture});
}

void Backend::onFinished(int exitCode, QProcess::ExitStatus status) {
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
  if (!parseResult(out)) {
    setError(QStringLiteral("The replay provider returned malformed output."));
    finish();
    return;
  }
  finish();
}

void Backend::onError(QProcess::ProcessError error) {
  if (error == QProcess::FailedToStart) {
    m_timeout.stop();
    setError(QStringLiteral("Could not start the replay provider."));
    finish();
  }
}

void Backend::onTimeout() {
  if (m_process) {
    m_process->kill();
  }
  setError(QStringLiteral("The replay provider timed out."));
  finish();
}

bool Backend::parseResult(const QByteArray &json) {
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
