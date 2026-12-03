//! Native fullscreen and the explicit virtual fullscreen command.

use bevy::prelude::*;

use crate::commands::{Command, Operation};
use crate::config::Config;
use crate::ecs::workspace::PaneruFullscreen;
use crate::ecs::{ActiveWorkspaceMarker, FullWidthMarker, layout::LayoutStrip};
use crate::events::Event;
use crate::manager::Window;

use super::*;

const FULLSCREEN_WORKSPACE_ID: WorkspaceId = TEST_WORKSPACE_ID + 100;

/// The virtual index of the strip holding `entity`, and whether it is active.
fn row_of(world: &mut World, entity: Entity) -> (u32, bool) {
    let mut strips = world.query::<(&LayoutStrip, Has<ActiveWorkspaceMarker>)>();
    strips
        .iter(world)
        .find(|(strip, _)| strip.contains(entity))
        .map(|(strip, active)| (strip.virtual_index, active))
        .expect("window is in a strip")
}

fn width_of(world: &mut World, entity: Entity) -> i32 {
    world
        .get::<crate::manager::Window>(entity)
        .expect("window")
        .frame()
        .width()
}

fn is_paneru_fullscreen(world: &mut World, entity: Entity) -> bool {
    let entity = world.entity(entity);
    entity.contains::<PaneruFullscreen>() && entity.contains::<FullWidthMarker>()
}

#[test]
fn fullscreen_command_fills_its_own_workspace_and_returns() {
    TestHarness::new()
        .with_windows(2)
        .with_focused_window(0)
        .on_iteration(2, |world, _state| {
            let window = find_window_entity(0, world);
            let sibling = find_window_entity(1, world);
            assert_eq!(row_of(world, window), (1, true), "own workspace, shown");
            assert_eq!(row_of(world, sibling).0, 0);
            assert!(is_paneru_fullscreen(world, window));
            assert_eq!(
                width_of(world, window),
                TEST_DISPLAY_WIDTH,
                "fills the screen"
            );
        })
        .on_iteration(4, |world, _state| {
            let window = find_window_entity(0, world);
            assert_eq!(row_of(world, window), (0, true), "back in its workspace");
            assert_eq!(
                width_of(world, window),
                TEST_WINDOW_WIDTH,
                "at its old width"
            );
            assert!(!world.entity(window).contains::<PaneruFullscreen>());
            assert!(!world.entity(window).contains::<FullWidthMarker>());
        })
        .run(vec![
            Event::Command {
                command: Command::PrintState,
            },
            Event::Command {
                command: Command::Window(Operation::Fullscreen),
            },
            Event::Command {
                command: Command::PrintState,
            },
            Event::Command {
                command: Command::Window(Operation::Fullscreen),
            },
            Event::Command {
                command: Command::PrintState,
            },
        ]);
}

#[test]
fn fullscreen_command_fills_the_workspace_of_a_lone_window_in_place() {
    TestHarness::new()
        .with_windows(1)
        .with_focused_window(0)
        .on_iteration(2, |world, _state| {
            let window = find_window_entity(0, world);
            assert_eq!(row_of(world, window), (0, true));
            assert!(is_paneru_fullscreen(world, window));
        })
        .on_iteration(4, |world, _state| {
            let window = find_window_entity(0, world);
            assert_eq!(row_of(world, window), (0, true));
            assert!(!world.entity(window).contains::<PaneruFullscreen>());
            assert!(!world.entity(window).contains::<FullWidthMarker>());
        })
        .run(vec![
            Event::Command {
                command: Command::PrintState,
            },
            Event::Command {
                command: Command::Window(Operation::Fullscreen),
            },
            Event::Command {
                command: Command::PrintState,
            },
            Event::Command {
                command: Command::Window(Operation::Fullscreen),
            },
            Event::Command {
                command: Command::PrintState,
            },
        ]);
}

#[test]
fn native_fullscreen_survives_the_legacy_option_and_virtual_fullscreen_command() {
    for options in ["", "[options]\nfullscreen_workspaces = true\n"] {
        let config = Config::try_from(options).expect("load config");

        let assert_native_fullscreen =
            |world: &mut World, _| {
                let window = find_window_entity(0, world);
                assert!(
                    world
                        .get::<Window>(window)
                        .expect("window")
                        .is_full_screen()
                );
                assert!(world.query::<&LayoutStrip>().iter(world).any(|strip| {
                    strip.id() == FULLSCREEN_WORKSPACE_ID && strip.contains(window)
                }));
            };

        TestHarness::new()
            .with_config(config)
            .with_windows(2)
            .with_focused_window(0)
            .on_iteration(0, |_world, state| {
                state.update_window(0, |window| {
                    window.workspace_id = FULLSCREEN_WORKSPACE_ID;
                    window.is_full_screen = true;
                });
                state.activate_workspace(TEST_DISPLAY_ID, FULLSCREEN_WORKSPACE_ID, true);
            })
            .on_iteration(1, assert_native_fullscreen)
            .on_iteration(3, assert_native_fullscreen)
            .run(vec![
                Event::Command {
                    command: Command::PrintState,
                },
                Event::SpaceChanged,
                Event::Command {
                    command: Command::Window(Operation::Fullscreen),
                },
                Event::Command {
                    command: Command::PrintState,
                },
            ]);
    }
}

#[test]
fn fullscreen_reuses_the_next_empty_workspace() {
    TestHarness::new()
        .with_windows(2)
        .with_focused_window(0)
        .on_iteration(2, |world, _state| {
            let rows = world.query::<&LayoutStrip>().iter(world).count();
            assert_eq!(rows, 2, "workspace 2 stays, empty, after leaving it");
        })
        .on_iteration(4, |world, _state| {
            let focused = world
                .query_filtered::<Entity, With<crate::ecs::FocusedMarker>>()
                .single(world)
                .expect("a focused window");
            assert_eq!(row_of(world, focused), (1, true), "the empty workspace");
            let rows = world.query::<&LayoutStrip>().iter(world).count();
            assert_eq!(rows, 2, "no workspace is added");
        })
        .run(vec![
            Event::Command {
                command: Command::PrintState,
            },
            Event::Command {
                command: Command::Window(Operation::VirtualNumber(1)),
            },
            Event::Command {
                command: Command::Window(Operation::VirtualNumber(0)),
            },
            Event::Command {
                command: Command::Window(Operation::Fullscreen),
            },
            Event::Command {
                command: Command::PrintState,
            },
        ]);
}
