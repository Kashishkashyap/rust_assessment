-- Your SQL goes here
CREATE TABLE IF NOT EXISTS articles (
  id SERIAL PRIMARY KEY,
  heading TEXT NOT NULL,
  description TEXT NOT NULL,
  image_url TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('publish','draft')),
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO articles (heading, description, image_url, status)
VALUES
(
  'Getting Started with Rust',
  'A beginner friendly guide to understand Rust basics and ownership.',
  'https://example.com/images/rust.png',
  'publish'
),
(
  'Async Programming in Tokio',
  'Learn how async/await works in Rust using the Tokio runtime.',
  'https://example.com/images/tokio.png',
  'draft'
),
(
  'Building APIs with Actix Web',
  'Step-by-step guide to building REST APIs using Actix Web and Diesel.',
  'https://example.com/images/actix.png',
  'publish'
);