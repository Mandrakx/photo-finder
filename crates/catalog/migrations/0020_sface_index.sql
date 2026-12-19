-- Recherche exacte par génération. Les vecteurs restent dans leur table canonique.
CREATE INDEX face_embeddings_by_generation ON face_embeddings (generation, face_id);
