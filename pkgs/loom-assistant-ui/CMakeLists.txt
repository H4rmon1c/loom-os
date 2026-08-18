cmake_minimum_required(VERSION 3.22)
project(loom-assistant VERSION 0.0.4 LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 17)
find_package(Qt6 REQUIRED COMPONENTS Core Gui Qml Quick QuickControls2 Test)
qt_standard_project_setup()

# The exact Nix store path to the replay provider is injected at build time.
# The process is launched with a fixed argument array and never through a shell.
set(ASSISTANT_REPLAY_BIN "loom-provider-replay" CACHE STRING "Path to the deterministic replay provider binary")
# The exact Nix store path to the read-only diagnostic core is injected at build
# time. It is launched with a fixed capability string and fixed --json argument.
set(ASSISTANT_CORE_BIN "loom-assistant-core" CACHE STRING "Path to the read-only diagnostic core binary")

qt_add_executable(loom-assistant main.cpp backend.cpp)
target_include_directories(loom-assistant PRIVATE ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(loom-assistant PRIVATE Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::QuickControls2)
target_compile_definitions(loom-assistant PRIVATE ASSISTANT_REPLAY_BIN="${ASSISTANT_REPLAY_BIN}" ASSISTANT_CORE_BIN="${ASSISTANT_CORE_BIN}")

install(TARGETS loom-assistant RUNTIME DESTINATION bin)
install(FILES org.loom.Assistant.desktop DESTINATION share/applications)
install(FILES org.loom.Assistant.metainfo.xml DESTINATION share/metainfo)
install(FILES "${LOOM_LOGO}" DESTINATION share/icons/hicolor/scalable/apps RENAME org.loom.Assistant.svg)
install(FILES Main.qml DESTINATION share/loom-assistant)
# The logo is also shipped alongside the QML so relative image references resolve.
install(FILES "${LOOM_LOGO}" DESTINATION share/loom-assistant RENAME org.loom.Assistant.svg)
install(DIRECTORY fixtures/ DESTINATION share/loom-assistant/fixtures)

# Headless self-test / unit tests for the read-only backend.
enable_testing()
qt_add_executable(loom-assistant-tests tests/test_backend.cpp backend.cpp)
target_include_directories(loom-assistant-tests PRIVATE ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(loom-assistant-tests PRIVATE Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::QuickControls2 Qt6::Test)
target_compile_definitions(loom-assistant-tests PRIVATE ASSISTANT_REPLAY_BIN="${ASSISTANT_REPLAY_BIN}" ASSISTANT_CORE_BIN="${ASSISTANT_CORE_BIN}" LOOM_TEST_FIXTURE_DIR="${CMAKE_CURRENT_SOURCE_DIR}/fixtures")
add_test(NAME loom-assistant-tests COMMAND loom-assistant-tests)
