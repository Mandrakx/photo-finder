CREATE TABLE unknown_face_group_result (
    singleton INTEGER PRIMARY KEY CHECK (singleton=1),
    input_signature BLOB NOT NULL,
    groups_json TEXT NOT NULL
) STRICT;
