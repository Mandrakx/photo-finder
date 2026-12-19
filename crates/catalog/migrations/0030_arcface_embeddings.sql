-- Les références ArcFace sont incompatibles avec les index et seuils SFace.
-- face_id identifie aussi la génération du détecteur et la révision de la photo.
CREATE TABLE arcface_embeddings (
    face_id TEXT NOT NULL REFERENCES face_regions(face_id) ON DELETE CASCADE,
    weights_sha256 BLOB NOT NULL CHECK (length(weights_sha256) = 32),
    alignment_version TEXT NOT NULL CHECK (length(alignment_version) > 0),
    vector BLOB NOT NULL CHECK (length(vector) = 2048),
    PRIMARY KEY (face_id, weights_sha256, alignment_version)
) STRICT;
