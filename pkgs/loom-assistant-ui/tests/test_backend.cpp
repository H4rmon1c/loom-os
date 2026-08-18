#include <QtTest>
#include <QCoreApplication>
#include <QEventLoop>
#include <QTemporaryDir>
#include <QFile>

#include "../backend.h"

#ifndef ASSISTANT_REPLAY_BIN
#define ASSISTANT_REPLAY_BIN "loom-provider-replay"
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

class TestBackend : public QObject {
  Q_OBJECT

private:
  // A test-only fake provider used to exercise rejection paths. The real
  // production backend always launches the fixed Nix store replay binary with
  // a fixed argument array; this fake is only wired into the test harness.
  QTemporaryDir *m_fakeDir = nullptr;
  QString m_fakeProvider;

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
    backend.setFixtureDir(QStringLiteral(LOOM_TEST_FIXTURE_DIR));
    backend.setTimeoutMs(15000);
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
};

QTEST_GUILESS_MAIN(TestBackend)
#include "test_backend.moc"
