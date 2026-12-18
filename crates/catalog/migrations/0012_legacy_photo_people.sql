-- Les associations antérieures au nommage des cadres restent des décisions
-- portant sur la photo entière. Elles ne désignent aucune zone de référence.
CREATE TABLE legacy_photo_people (
    photo_id TEXT NOT NULL REFERENCES photos (photo_id) ON DELETE CASCADE,
    person_id TEXT NOT NULL REFERENCES people (person_id),
    PRIMARY KEY (photo_id, person_id)
) STRICT;

INSERT INTO legacy_photo_people (photo_id, person_id)
SELECT photo_id, person_id FROM photo_people;
