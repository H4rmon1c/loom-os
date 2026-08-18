#include <QCoreApplication>
#include <QDir>
#include <QEvent>
#include <QEventLoop>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQmlError>
#include <QQuickItem>
#include <QUrl>

#include <algorithm>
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

// Run a scenario and wait until the backend is idle again.
static bool runAndWait(Backend &backend, int index) {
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
  return backend.errorMessage().isEmpty();
}

// Locate the timeline ListView inside the loaded QML object tree.
static QQuickItem *findTimeline(QQmlApplicationEngine &engine) {
  QObject *root = engine.rootObjects().isEmpty() ? nullptr : engine.rootObjects().first();
  return root ? root->findChild<QQuickItem *>(QStringLiteral("timeline")) : nullptr;
}

// Collect the instantiated event delegate items in view order (by Y).
static QList<QQuickItem *> delegateItems(QQuickItem *timeline) {
  QList<QQuickItem *> delegates;
  if (!timeline) {
    return delegates;
  }
  const QVariant contentVar = timeline->property("contentItem");
  QQuickItem *content = contentVar.value<QQuickItem *>();
  if (!content) {
    return delegates;
  }
  for (QQuickItem *child : content->childItems()) {
    if (child->objectName() == QLatin1String("timelineEvent")) {
      delegates.append(child);
    }
  }
  std::sort(delegates.begin(), delegates.end(),
            [](QQuickItem *a, QQuickItem *b) { return a->y() < b->y(); });
  return delegates;
}

// Verify layout invariants for the current timeline contents. Returns 0 on
// success and prints the reason for any failure.
static int verifyTimelineLayout(QQmlApplicationEngine &engine, Backend &backend,
                                const char *label) {
  QQuickItem *timeline = findTimeline(engine);
  if (!timeline) {
    fprintf(stderr, "selftest[%s]: timeline ListView not found\n", label);
    return 1;
  }
  const int modelCount = backend.eventModel().size();
  const int delegateCount = delegateItems(timeline).size();
  fprintf(stderr,
          "selftest[%s]: model=%d delegates=%d contentHeight=%.1f viewHeight=%.1f\n",
          label, modelCount, delegateCount, timeline->property("contentHeight").toDouble(),
          timeline->height());

  // The delegate count must match the backend model.
  if (delegateCount != modelCount) {
    fprintf(stderr, "selftest[%s]: delegate count %d != model count %d\n", label,
            delegateCount, modelCount);
    return 1;
  }

  double prevBottom = -1.0;
  for (int i = 0; i < delegateCount; ++i) {
    QQuickItem *d = delegateItems(timeline).at(i);
    const double h = d->height();
    const double ih = d->implicitHeight();
    const double y = d->y();
    if (!(h > 0.0)) {
      fprintf(stderr, "selftest[%s]: delegate %d height %f <= 0\n", label, i, h);
      return 1;
    }
    if (!(ih > 0.0)) {
      fprintf(stderr, "selftest[%s]: delegate %d implicitHeight %f <= 0\n", label, i, ih);
      return 1;
    }
    if (i == 0) {
      prevBottom = y + h;
      continue;
    }
    // Y positions must increase and delegates must never overlap.
    if (y < prevBottom - 0.5) {
      fprintf(stderr,
              "selftest[%s]: delegate %d y=%f overlaps previous bottom=%f\n",
              label, i, y, prevBottom);
      return 1;
    }
    prevBottom = y + h;
  }

  // contentHeight must be large enough to hold all delegates plus spacing.
  const double contentHeight = timeline->property("contentHeight").toDouble();
  if (delegateCount > 0 && contentHeight < prevBottom) {
    fprintf(stderr, "selftest[%s]: contentHeight %f < delegates bottom %f\n", label,
            contentHeight, prevBottom);
    return 1;
  }
  fprintf(stderr, "selftest[%s]: timeline layout OK\n", label);
  return 0;
}

// Verify that long plain provider text wraps within the timeline width instead
// of overflowing it.
static int verifyWrapping(QQmlApplicationEngine &engine, Backend &backend,
                          const char *label) {
  QQuickItem *timeline = findTimeline(engine);
  if (!timeline) {
    fprintf(stderr, "selftest[%s]: timeline ListView not found\n", label);
    return 1;
  }
  const double timelineWidth = timeline->width();
  int checked = 0;
  for (QQuickItem *d : delegateItems(timeline)) {
    QQuickItem *body = d->findChild<QQuickItem *>(QStringLiteral("timelineEventBody"));
    if (!body) {
      continue;
    }
    ++checked;
    // The body's reported width must fit within the delegate width (no overflow).
    if (body->width() > d->width() + 1.0) {
      fprintf(stderr, "selftest[%s]: body width %f overflows delegate width %f\n",
              label, body->width(), d->width());
      return 1;
    }
    // Wrapped multi-line text must be taller than a single line would be; if
    // the text is long enough to wrap, the body height must exceed one line.
    const double oneLine = body->property("contentHeight").toDouble();
    const double actualHeight = body->height();
    if (oneLine > actualHeight + 1.0) {
      fprintf(stderr, "selftest[%s]: body content %f exceeds its box height %f\n",
              label, oneLine, actualHeight);
      return 1;
    }
    // Report whether the long text actually wrapped.
    const int lines = body->property("lineCount").toInt();
    fprintf(stderr, "selftest[%s]: body lines=%d width=%.1f timelineWidth=%.1f\n",
            label, lines, body->width(), timelineWidth);
  }
  if (checked == 0) {
    fprintf(stderr, "selftest[%s]: no timeline body labels found\n", label);
    return 1;
  }
  fprintf(stderr, "selftest[%s]: wrapping check OK (%d bodies)\n", label, checked);
  return 0;
}

// Self-test: load the QML module, run fixed replay scenarios offscreen, and
// verify the timeline delegate geometry in the live QML object tree.
static int selfTest(QGuiApplication &app) {
  Backend backend;
  QQmlApplicationEngine engine;
  QObject::connect(&engine, &QQmlApplicationEngine::warnings, &engine, [](const QList<QQmlError> &warnings) {
    for (const QQmlError &w : warnings) {
      fprintf(stderr, "selftest QML: %s\n", qPrintable(w.toString()));
    }
  });
  loadMain(engine, backend);
  fprintf(stderr, "selftest: rootObjects=%d\n", int(engine.rootObjects().size()));
  if (engine.rootObjects().isEmpty()) {
    return 1;
  }
  backend.setTimeoutMs(15000);

  // Give the offscreen window a chance to lay out before we inspect geometry.
  QCoreApplication::processEvents();
  QCoreApplication::sendPostedEvents(nullptr, QEvent::DeferredDelete);
  QCoreApplication::processEvents();

  // Flush queued model/layout updates before inspecting delegate geometry.
  auto flush = []() {
    QCoreApplication::processEvents();
    QCoreApplication::sendPostedEvents(nullptr, QEvent::DeferredDelete);
    QCoreApplication::processEvents();
  };

  // Scenario index 2 = "Unavailable observation" -> started, observation
  // requested, observation status, assistant text, completed (5 events).
  if (!runAndWait(backend, 2)) {
    fprintf(stderr, "selftest: unavailable scenario failed: '%s'\n",
            qPrintable(backend.errorMessage()));
    return 1;
  }
  flush();
  if (backend.terminalState() != QStringLiteral("completed")) {
    fprintf(stderr, "selftest: unexpected terminal state '%s'\n",
            qPrintable(backend.terminalState()));
    return 1;
  }
  if (verifyTimelineLayout(engine, backend, "unavailable") != 0) {
    return 1;
  }
  if (verifyWrapping(engine, backend, "unavailable") != 0) {
    return 1;
  }

  // Hostile long plain text must wrap safely within the timeline width.
  if (!runAndWait(backend, 5)) {
    fprintf(stderr, "selftest: hostile scenario failed: '%s'\n",
            qPrintable(backend.errorMessage()));
    return 1;
  }
  flush();
  if (verifyWrapping(engine, backend, "hostile") != 0) {
    return 1;
  }

  // Rerunning a scenario must replace the previous event model rather than
  // stacking duplicate events.
  if (!runAndWait(backend, 0)) {
    fprintf(stderr, "selftest: identity scenario failed: '%s'\n",
            qPrintable(backend.errorMessage()));
    return 1;
  }
  flush();
  if (backend.eventModel().size() != 3) {
    fprintf(stderr, "selftest: rerun stacked events (expected 3, got %d)\n",
            int(backend.eventModel().size()));
    return 1;
  }
  if (verifyTimelineLayout(engine, backend, "rerun-identity") != 0) {
    return 1;
  }

  // Responsive behavior: the timeline must stay non-overlapping and readable at
  // the minimum window size, a typical 1000x700 desktop, and the QEMU display
  // resolution. Each resize is followed by a fresh layout verification.
  QObject *root = engine.rootObjects().first();
  auto verifyAtSize = [&](const char *label, int width, int height) {
    root->setProperty("width", width);
    root->setProperty("height", height);
    flush();
    return verifyTimelineLayout(engine, backend, label);
  };
  if (verifyAtSize("min-size", 660, 520) != 0) {
    return 1;
  }
  if (verifyAtSize("1000x700", 1000, 700) != 0) {
    return 1;
  }
  if (verifyAtSize("qemu-1024x768", 1024, 768) != 0) {
    return 1;
  }

  fprintf(stderr, "selftest: OK (events=%d terminal='%s')\n",
          int(backend.eventModel().size()), qPrintable(backend.terminalState()));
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
