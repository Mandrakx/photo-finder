CREATE TABLE face_separations (
    first_face_id TEXT NOT NULL REFERENCES face_regions (face_id) ON DELETE CASCADE,
    second_face_id TEXT NOT NULL REFERENCES face_regions (face_id) ON DELETE CASCADE,
    CHECK (first_face_id < second_face_id),
    PRIMARY KEY (first_face_id, second_face_id)
) STRICT;
