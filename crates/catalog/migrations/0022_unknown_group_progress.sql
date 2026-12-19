CREATE TABLE unknown_group_progress (
    singleton INTEGER PRIMARY KEY CHECK (singleton=1),
    input_signature BLOB NOT NULL,
    left_page INTEGER NOT NULL,
    right_page INTEGER NOT NULL,
    neighbors TEXT NOT NULL
) STRICT;
