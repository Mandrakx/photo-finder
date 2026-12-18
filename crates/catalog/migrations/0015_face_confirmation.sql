CREATE TABLE confirmed_face_people (
    face_id TEXT PRIMARY KEY REFERENCES face_regions (face_id) ON DELETE CASCADE,
    person_id TEXT NOT NULL REFERENCES people (person_id)
) STRICT;
