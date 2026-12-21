//! Choose the Task Timeline layout, date shortcuts and task card details.
use tenko_workspace_sdk::{export_workspace, EditorView, Kind, Part, Slot, TaskTool};

/// Choose what a task card shows and which windows are one click away.
/// Restoring a timeline never changes its saved range.
fn task_tools(card: &str, days: u16) -> Vec<TaskTool> {
    use TaskTool::*;
    let mut tools = match card {
        "focus" => vec![Status, Priority, Dates],
        "planning" => vec![Description, Status, Dates, Recurrence, Zone, Tags],
        "triage" => vec![Type, Status, Priority, Tags, Properties],
        _ => vec![Description, Type, Status, Priority, Dates, Recurrence, Zone, Tags, Properties, History],
    };
    tools.extend([Previous, Today, Next, Days(days)]);
    for extra in [7, 90] {
        if extra != days { tools.push(Days(extra)); }
    }
    tools
}

// Tenko's own Task Timeline and task card, arranged by the `editor-view`
// setting (editors `timeline` and `task-card`). Tenko sends only that choice,
// draws every bar and card from its own records and runs every command. The
// `card` setting (Details on Task cards) still decides which facts a card has.
// - timeline parts: `shortcuts` and `range` (required) in toolbar order, the
//   shortcuts hidden when left out. `status`, the count line, sits above
//   `bars` when listed before them, below when listed after, and is hidden
//   when left out (errors still show). `bars` (required) takes at most one
//   level, `status`, `priority` or `type`: one lane per value. columns: at
//   most two of status, priority, type and due after each bar's title.
//   compact: lower lanes.
// - task-card parts: the blocks description, schedule, facts, tags and pills
//   in order. The detail groups scheduling, properties, activity and
//   identifiers, in order, sit where the first one listed is. `card`
//   (required) is the footer: the affirmative `complete` (Mark complete) and
//   the tools `edit` (required) and `collapse`. columns: the pills in order,
//   from type, status, priority, start, due, recurrence and zone (completed
//   is accepted, and the card keeps that date in Activity). compact: the
//   compact card.
// A part, group or pill left out is not drawn. Keep `standard` first: it
// reproduces Tenko's layout.
const TIMELINE: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: &[],
    parts: &[
        Part::of("shortcuts", Kind::Summary),
        Part::of("range", Kind::Summary),
        Part::of("status", Kind::Summary),
        Part::of("bars", Kind::Records),
    ],
};

// Lanes: one compact lane per status, each bar's priority and due date after
// its title, and the count line below the bars.
const TIMELINE_LANES: EditorView = EditorView {
    compact: true,
    tools: &[],
    columns: &[("priority", "Priority"), ("due", "Due")],
    parts: &[
        Part::of("shortcuts", Kind::Summary),
        Part::of("range", Kind::Summary),
        Part { groups: &["status"], ..Part::of("bars", Kind::Records) },
        Part::of("status", Kind::Summary),
    ],
};

/// The task card's pills in Tenko's order.
const PILLS: &[(&str, &str)] = &[
    ("type", "Type"), ("status", "Status"), ("priority", "Priority"), ("start", "Start"),
    ("due", "Due"), ("completed", "Completed"), ("recurrence", "Repeats"), ("zone", "Time zone"),
];

const CARD: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: PILLS,
    parts: &[
        Part::of("description", Kind::Summary),
        Part::of("schedule", Kind::Summary),
        Part::of("facts", Kind::Summary),
        Part::of("tags", Kind::Summary),
        Part::of("pills", Kind::Summary),
        Part::of("scheduling", Kind::Summary),
        Part::of("properties", Kind::Summary),
        Part::of("activity", Kind::Summary),
        Part::of("identifiers", Kind::Summary),
        Part { affirmative: &[Slot("complete", "", "")], tools: &[Slot("edit", "", ""), Slot("collapse", "", "")],
            ..Part::of("card", Kind::Records) },
    ],
};

// Lanes: the card shows its tags first, only Scheduling options among the
// detail groups and no Mark complete. Edit task and Collapse stay.
const CARD_LANES: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: PILLS,
    parts: &[
        Part::of("tags", Kind::Summary),
        Part::of("description", Kind::Summary),
        Part::of("schedule", Kind::Summary),
        Part::of("facts", Kind::Summary),
        Part::of("pills", Kind::Summary),
        Part::of("scheduling", Kind::Summary),
        Part { tools: &[Slot("edit", "", ""), Slot("collapse", "", "")], ..Part::of("card", Kind::Records) },
    ],
};

/// The Task Timeline's and task card's arrangement for one `editor-view`
/// choice. An unknown choice keeps Tenko's layout, and an editor this package
/// does not arrange gets none.
fn editor_view(editor: &str, choice: &str) -> Option<&'static EditorView> {
    match (editor, choice) {
        ("timeline", "lanes") => Some(&TIMELINE_LANES),
        ("timeline", _) => Some(&TIMELINE),
        ("task-card", "lanes") => Some(&CARD_LANES),
        ("task-card", _) => Some(&CARD),
        _ => None,
    }
}

export_workspace!(view = editor_view, task_tools = task_tools);
