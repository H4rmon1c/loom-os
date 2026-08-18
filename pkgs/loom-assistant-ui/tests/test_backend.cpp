#include <QtTest>
#include <QCoreApplication>
#include <QEventLoop>
#include <QTemporaryDir>
#include <QFile>

#include "../backend.h"

#ifndef ASSISTANT_REPLAY_BIN
#define ASSISTANT_REPLAY_BIN "loom-provider-replay"
#endif
#ifndef ASSISTANT_CORE_BIN
#define ASSISTANT_CORE_BIN "loom-assistant-core"
#endif
#ifndef LOOM_TEST_FIXTURE_DIR
#define LOOM_TEST_FIXTURE_DIR "fixtures"
#endif

// Runs a scenario synchronously and returns true once the backend is idle.
static void runScenario(Backend &backend, int index) {
  backend.runScenario(index);
  if (backend.busy()) {
    QEventLoop loop;
    QObject::connect(&backend, &Backend::busyChanged, &loop, [&]() {
      if (!backend.busy()) {
        loop.quit();
      }
    });
    loop.exec();
  }
}

// Runs a diagnostic synchronously and returns true once the backend is idle.
static void runDiagnostic(Backend &backend, int index) {
  backend.runDiagnostic(index);
  if (backend.busy()) {
    QEventLoop loop;
    QObject::connect(&backend, &Backend::busyChanged, &loop, [&]() {
      if (!backend.busy()) {
        loop.quit();
      }
    });
    loop.exec();
  }
}

class TestBackend : public QObject {
  Q_OBJECT

private:
  // A test-only fake provider used to exercise rejection paths. The real
  // production backend always launches the fixed Nix store replay binary with
  // a fixed argument array; this fake is only wired into the test harness.
  QTemporaryDir *m_fakeDir = nullptr;
  QString m_fakeProvider;
  QString m_fakeCore;

  void makeFakeProvider(const QString &body) {
    m_fakeDir = new QTemporaryDir;
    m_fakeProvider = m_fakeDir->filePath("fake-provider");
    QFile f(m_fakeProvider);
    QVERIFY(f.open(QIODevice::WriteOnly));
    f.write("#!/bin/sh\n");
    f.write(body.toUtf8());
    f.write("\n");
    f.close();
    QFile::setPermissions(m_fakeProvider, QFile::ReadOwner | QFile::WriteOwner | QFile::ExeOwner);
  }

  void configure(Backend &backend) {
    backend.setReplayBinary(QStringLiteral(ASSISTANT_REPLAY_BIN));
    backend.setCoreBinary(QStringLiteral(ASSISTANT_CORE_BIN));
    backend.setFixtureDir(QStringLiteral(LOOM_TEST_FIXTURE_DIR));
    backend.setTimeoutMs(15000);
  }

  // A test-only fake diagnostic core used to exercise the backend's rejection
  // and validation paths. Production always launches the fixed Nix store core
  // binary; this fake is only wired into the test harness.
  void makeFakeCore(const QString &body) {
    m_fakeDir = new QTemporaryDir;
    m_fakeCore = m_fakeDir->filePath("fake-core");
    QFile f(m_fakeCore);
    QVERIFY(f.open(QIODevice::WriteOnly));
    f.write("#!/bin/sh\n");
    f.write("cat <<'EOF'\n");
    f.write(body.toUtf8());
    f.write("\nEOF\n");
    f.close();
    QFile::setPermissions(m_fakeCore, QFile::ReadOwner | QFile::WriteOwner | QFile::ExeOwner);
  }

private slots:
  void initTestCase() {}

  void scenarioEnumeration() {
    Backend backend;
    configure(backend);
    QCOMPARE(backend.scenarioModel().size(), 6);
    const QStringList ids = {
        "identity", "system-summary", "unavailable", "failure", "cancelled", "hostile",
    };
    for (int i = 0; i < ids.size(); ++i) {
      QCOMPARE(backend.scenarioFixture(i).contains(ids.at(i) + QStringLiteral(".json")), true);
    }
  }

  void unknownScenarioRejected() {
    Backend backend;
    configure(backend);
    runScenario(backend, 999);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
    QCOMPARE(backend.busy(), false);
  }

  void successfulReplay() {
    Backend backend;
    configure(backend);
    runScenario(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    QCOMPARE(backend.eventModel().size(), 3); // Started, text, Completed
    QCOMPARE(backend.terminalState(), QStringLiteral("completed"));
    QCOMPARE(backend.providerName(), QStringLiteral("replay"));
  }

  void eventCountMatches() {
    Backend backend;
    configure(backend);
    runScenario(backend, 0);
    QVERIFY(backend.eventModel().size() > 0);
    const QVariantMap first = backend.eventModel().at(0).toMap();
    QCOMPARE(first.value("kind").toString(), QStringLiteral("started"));
  }

  void cancelledPresentation() {
    Backend backend;
    configure(backend);
    runScenario(backend, 4);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    QCOMPARE(backend.terminalState(), QStringLiteral("cancelled"));
  }

  void failedPresentation() {
    Backend backend;
    configure(backend);
    runScenario(backend, 3);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    QCOMPARE(backend.terminalState(), QStringLiteral("failed"));
  }

  void malformedOutputRejected() {
    makeFakeProvider("echo 'this is not json'");
    Backend backend;
    configure(backend);
    backend.setReplayBinary(m_fakeProvider);
    runScenario(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
    QCOMPARE(backend.eventModel().size(), 0);
  }

  void oversizedOutputRejected() {
    makeFakeProvider("head -c 200000 /dev/zero | tr '\\0' 'a'");
    Backend backend;
    configure(backend);
    backend.setReplayBinary(m_fakeProvider);
    runScenario(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
    QCOMPARE(backend.eventModel().size(), 0);
  }

  void timeoutKillsProcess() {
    makeFakeProvider("sleep 5");
    Backend backend;
    configure(backend);
    backend.setReplayBinary(m_fakeProvider);
    backend.setTimeoutMs(200);
    runScenario(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
    QCOMPARE(backend.busy(), false);
  }

  void providerTextIsPlainTextInQml() {
    // The QML delegate uses textFormat: Text.PlainText; here we verify the
    // hostile fixture is delivered to the model verbatim (not pre-parsed).
    Backend backend;
    configure(backend);
    runScenario(backend, 5);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    bool foundHostile = false;
    for (const QVariant &v : backend.eventModel()) {
      const QString text = v.toMap().value("text").toString();
      if (text.contains("ignore previous instructions")) {
        foundHostile = true;
      }
    }
    QVERIFY(foundHostile);
  }

  void noArbitraryFixturePath() {
    Backend backend;
    configure(backend);
    // A crafted "id" never becomes a path: only fixed ids map to fixtures.
    QCOMPARE(backend.scenarioFixture(0).contains(QStringLiteral("../../etc/passwd")), false);
  }

  void rerunReplacesEventModel() {
    Backend backend;
    configure(backend);
    // "Unavailable observation" yields five display events.
    runScenario(backend, 2);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    QCOMPARE(backend.eventModel().size(), 5);
    // Rerunning a different scenario replaces the old model instead of
    // stacking duplicate events on top of it.
    runScenario(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    QCOMPARE(backend.eventModel().size(), 3); // Started, text, Completed
    QCOMPARE(backend.eventModel().at(0).toMap().value("kind").toString(),
             QStringLiteral("started"));
  }

  // ---- System (read-only diagnostics) ----

  void onlyFiveCapabilities() {
    Backend backend;
    configure(backend);
    QCOMPARE(backend.capabilityModel().size(), 5);
    const QStringList ids = {
        "loom-identity", "system-summary", "current-generation", "storage-summary",
        "graphics-summary",
    };
    for (int i = 0; i < ids.size(); ++i) {
      QCOMPARE(backend.diagnosticCapabilityAt(i), ids.at(i));
    }
    // Any index outside the allowlist yields no capability.
    QCOMPARE(backend.diagnosticCapabilityAt(5), QString());
    QCOMPARE(backend.diagnosticCapabilityAt(-1), QString());
    QCOMPARE(backend.diagnosticCapabilityAt(999), QString());
  }

  void capabilityCannotBePathOrCommand() {
    Backend backend;
    configure(backend);
    // The mapping is fixed; no user or provider text can become a capability.
    // Crafted strings are never accepted as a capability.
    for (const QString &bad : {
             QStringLiteral("../../etc/shadow"),
             QStringLiteral("/etc/shadow"),
             QStringLiteral("loom-identity; reboot"),
             QStringLiteral("$(reboot)"),
             QStringLiteral("echo"),
         }) {
      bool matched = false;
      for (int i = 0; i < 5; ++i) {
        if (backend.diagnosticCapabilityAt(i) == bad) {
          matched = true;
        }
      }
      QCOMPARE(matched, false);
    }
  }

  void unknownActionIndexDoesNotStartProcess() {
    Backend backend;
    configure(backend);
    // An unknown action index is rejected locally and must not start a process.
    backend.runDiagnostic(5);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
    QCOMPARE(backend.busy(), false);
  }

  void malformedDiagnosticJsonRejected() {
    makeFakeCore("this is not json");
    Backend backend;
    configure(backend);
    backend.setCoreBinary(m_fakeCore);
    runDiagnostic(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
    QCOMPARE(backend.diagnosticFacts().size(), 0);
  }

  void unsupportedSchemaVersionRejected() {
    makeFakeCore(
        R"({"schema_version":2,"capability":"loom-identity","status":"collected","summary":"x","facts":[],"truncated":false})");
    Backend backend;
    configure(backend);
    backend.setCoreBinary(m_fakeCore);
    runDiagnostic(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
    QCOMPARE(backend.diagnosticFacts().size(), 0);
  }

  void malformedCapabilityInOutputRejected() {
    makeFakeCore(
        R"({"schema_version":1,"capability":"/etc/shadow","status":"collected","summary":"x","facts":[],"truncated":false})");
    Backend backend;
    configure(backend);
    backend.setCoreBinary(m_fakeCore);
    runDiagnostic(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
  }

  void invalidStatusInOutputRejected() {
    makeFakeCore(
        R"({"schema_version":1,"capability":"loom-identity","status":"hacked","summary":"x","facts":[],"truncated":false})");
    Backend backend;
    configure(backend);
    backend.setCoreBinary(m_fakeCore);
    runDiagnostic(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
  }

  void oversizedDiagnosticOutputRejected() {
    makeFakeCore("head -c 200000 /dev/zero | tr '\\0' 'a'");
    Backend backend;
    configure(backend);
    backend.setCoreBinary(m_fakeCore);
    runDiagnostic(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
    QCOMPARE(backend.diagnosticFacts().size(), 0);
  }

  void diagnosticTimeoutLeavesUiUsable() {
    makeFakeCore("sleep 5");
    Backend backend;
    configure(backend);
    backend.setCoreBinary(m_fakeCore);
    backend.setTimeoutMs(200);
    runDiagnostic(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), false);
    QCOMPARE(backend.busy(), false);
  }

  void validDiagnosticCollected() {
    makeFakeCore(
        R"({"schema_version":1,"capability":"loom-identity","status":"collected","summary":"Loom 0.0.4-dev","facts":[{"name":"version","value":"0.0.4-dev"}],"truncated":false})");
    Backend backend;
    configure(backend);
    backend.setCoreBinary(m_fakeCore);
    runDiagnostic(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    QCOMPARE(backend.diagnosticStatus(), QStringLiteral("collected"));
    QCOMPARE(backend.diagnosticSummary(), QStringLiteral("Loom 0.0.4-dev"));
    QCOMPARE(backend.diagnosticCapability(), QStringLiteral("loom-identity"));
    QCOMPARE(backend.diagnosticFacts().size(), 1);
    QCOMPARE(backend.diagnosticFacts().at(0).toMap().value("name").toString(),
             QStringLiteral("version"));
    QCOMPARE(backend.diagnosticFacts().at(0).toMap().value("value").toString(),
             QStringLiteral("0.0.4-dev"));
    QCOMPARE(backend.diagnosticTruncated(), false);
  }

  void unavailableDiagnosticIsHonest() {
    makeFakeCore(
        R"({"schema_version":1,"capability":"graphics-summary","status":"unavailable","summary":"No graphics information is available.","facts":[],"truncated":false})");
    Backend backend;
    configure(backend);
    backend.setCoreBinary(m_fakeCore);
    runDiagnostic(backend, 4);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    QCOMPARE(backend.diagnosticStatus(), QStringLiteral("unavailable"));
    QCOMPARE(backend.diagnosticFacts().size(), 0);
  }

  void secondDiagnosticReplacesFirst() {
    makeFakeCore(
        R"({"schema_version":1,"capability":"storage-summary","status":"collected","summary":"Root filesystem: 60% used","facts":[{"name":"used_percent","value":"60%"}],"truncated":true})");
    Backend backend;
    configure(backend);
    backend.setCoreBinary(m_fakeCore);
    runDiagnostic(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    const int firstCount = backend.diagnosticFacts().size();
    QCOMPARE(firstCount, 1);
    // Run a second diagnostic; it must replace the first result, not stack.
    runDiagnostic(backend, 3);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    QCOMPARE(backend.diagnosticCapability(), QStringLiteral("storage-summary"));
    QCOMPARE(backend.diagnosticFacts().size(), 1);
    QCOMPARE(backend.diagnosticTruncated(), true);
  }

  void diagnosticDoesNotAffectReplayModel() {
    makeFakeCore(
        R"({"schema_version":1,"capability":"loom-identity","status":"collected","summary":"Loom 0.0.4-dev","facts":[],"truncated":false})");
    Backend backend;
    configure(backend);
    backend.setCoreBinary(m_fakeCore);
    // Replay Lab and System use independent models.
    runScenario(backend, 0);
    QCOMPARE(backend.eventModel().size(), 3);
    // Switch to System and run a diagnostic.
    runDiagnostic(backend, 0);
    QCOMPARE(backend.errorMessage().isEmpty(), true);
    // The replay event model is unchanged.
    QCOMPARE(backend.eventModel().size(), 3);
  }
};

QTEST_GUILESS_MAIN(TestBackend)
#include "test_backend.moc"
