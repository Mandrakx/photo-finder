CREATE TABLE rejected_face_people (
    face_id TEXT NOT NULL REFERENCES face_regions (face_id) ON DELETE CASCADE,
    person_id TEXT NOT NULL REFERENCES people (person_id),
    PRIMARY KEY (face_id, person_id)
) STRICT;
