#include <QCoreApplication>
#include <QDir>
#include <QEventLoop>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQmlError>
#include <QUrl>

#include <cstdio>

#include "backend.h"

// Resolve the installed Main.qml: <prefix>/share/loom-assistant/Main.qml.
static QString qmlMainPath() {
  return QCoreApplication::applicationDirPath() + QStringLiteral("/../share/loom-assistant/Main.qml");
}

static void loadMain(QQmlApplicationEngine &engine, Backend &backend) {
  engine.rootContext()->setContextProperty("backend", &backend);
  engine.load(QUrl::fromLocalFile(qmlMainPath()));
}

// Self-test: load the QML module, run a fixed replay scenario offscreen, and
// verify a non-empty validated event model and a terminal state, then exit.
static int selfTest(QGuiApplication &app) {
  Backend backend;
  QQmlApplicationEngine engine;
  QObject::connect(&engine, &QQmlApplicationEngine::warnings, &engine, [](const QList<QQmlError> &warnings) {
    for (const QQmlError &w : warnings) {
      fprintf(stderr, "selftest QML: %s\n", qPrintable(w.toString()));
    }
  });
  loadMain(engine, backend);
  fprintf(stderr, "selftest: rootObjects=%d\n", engine.rootObjects().size());
  if (engine.rootObjects().isEmpty()) {
    return 1;
  }

  backend.setTimeoutMs(15000);
  backend.runScenario(0);
  if (backend.busy()) {
    QEventLoop loop;
    QObject::connect(&backend, &Backend::busyChanged, &loop, [&]() {
      if (!backend.busy()) {
        loop.quit();
      }
    });
    loop.exec();
  }
  fprintf(stderr, "selftest: error='%s' events=%d terminal='%s'\n",
          qPrintable(backend.errorMessage()), backend.eventModel().size(),
          qPrintable(backend.terminalState()));

  if (!backend.errorMessage().isEmpty()) {
    return 1;
  }
  if (backend.eventModel().size() <= 0) {
    return 1;
  }
  if (backend.terminalState().isEmpty()) {
    return 1;
  }
  return 0;
}

int main(int argc, char *argv[]) {
  QGuiApplication app(argc, argv);
  if (app.arguments().contains("--self-test")) {
    return selfTest(app);
  }

  Backend backend;
  QQmlApplicationEngine engine;
  loadMain(engine, backend);
  if (engine.rootObjects().isEmpty()) {
    return 1;
  }
  return app.exec();
}
#include "main.moc"
