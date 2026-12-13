CREATE INDEX files_by_photo ON files (photo_id, file_id);
CREATE INDEX files_by_content ON files (content_id, file_id);

CREATE INDEX file_metadata_by_capture_date ON file_metadata (captured_at, file_id)
    WHERE captured_at IS NOT NULL;

CREATE INDEX photo_people_by_person ON photo_people (person_id, photo_id);
CREATE INDEX file_places_by_place ON file_places (place_id, file_id);
CREATE INDEX photo_place_overrides_by_place ON photo_place_overrides (place_id, photo_id)
    WHERE place_id IS NOT NULL;
