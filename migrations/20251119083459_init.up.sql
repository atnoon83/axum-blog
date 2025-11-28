-- Initialize blog application schema and core tables
-- Define the primary blog posts table
CREATE TABLE IF NOT EXISTS blog (
    id UUID PRIMARY KEY,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    description TEXT NOT NULL,
    author TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    published BOOLEAN NOT NULL DEFAULT FALSE,
    published_at TIMESTAMPTZ,
    tags TEXT[] NOT NULL DEFAULT '{}'
);

-- Indexes supporting publish status queries, scheduled publishing, and tag-based lookups
CREATE INDEX IF NOT EXISTS idx_blog_published ON blog (published);
CREATE INDEX IF NOT EXISTS idx_blog_published_at ON blog (published_at);
CREATE INDEX IF NOT EXISTS idx_blog_tags ON blog USING GIN (tags);

-- Define application users table holding authentication credentials and profile data
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    password TEXT NOT NULL,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Define nested comments table linked to blog posts and supporting threaded replies
CREATE TABLE IF NOT EXISTS comments (
    id UUID PRIMARY KEY,
    blog_id UUID NOT NULL,
    parent_id UUID,
    content TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT fk_comments_blog
        FOREIGN KEY (blog_id) REFERENCES blog(id)
        ON DELETE CASCADE,
    CONSTRAINT fk_comments_parent
        FOREIGN KEY (parent_id) REFERENCES comments(id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_comments_blog_id ON comments (blog_id);
CREATE INDEX IF NOT EXISTS idx_comments_parent_id ON comments (parent_id);

-- 通用触发函数：在更新前刷新 updated_at
CREATE OR REPLACE FUNCTION set_updated_at_timestamp()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- blog 表触发器
-- Ensure idempotency by removing stale trigger before recreation
DROP TRIGGER IF EXISTS set_blog_updated_at ON blog;
CREATE TRIGGER set_blog_updated_at
BEFORE UPDATE ON blog
FOR EACH ROW
EXECUTE FUNCTION set_updated_at_timestamp();

-- comments 表触发器
-- Recreate comments trigger after clearing any existing definition
DROP TRIGGER IF EXISTS set_comments_updated_at ON comments;
CREATE TRIGGER set_comments_updated_at
BEFORE UPDATE ON comments
FOR EACH ROW
EXECUTE FUNCTION set_updated_at_timestamp();

-- users 表触发器
-- Reset users trigger before applying the latest trigger logic
DROP TRIGGER IF EXISTS set_users_updated_at ON users;
CREATE TRIGGER set_users_updated_at
BEFORE UPDATE ON users
FOR EACH ROW
EXECUTE FUNCTION set_updated_at_timestamp();

-- 触发器在写入前会把标签转成小写、去掉空白、去重并保持有序（方便后续比较）
CREATE OR REPLACE FUNCTION normalize_blog_tags()
RETURNS TRIGGER AS $$
DECLARE
    normalized_tags TEXT[];
BEGIN
    IF NEW.tags IS NULL THEN
        RETURN NEW;
    END IF;

    SELECT ARRAY(
        SELECT DISTINCT lower(trim(tag))
        FROM unnest(NEW.tags) AS tag
        WHERE trim(tag) <> ''
        ORDER BY lower(trim(tag))
    )
    INTO normalized_tags;

    NEW.tags := normalized_tags;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Refresh tag normalization trigger to guarantee consistent behavior
DROP TRIGGER IF EXISTS trg_blog_normalize_tags ON blog;
CREATE TRIGGER trg_blog_normalize_tags
BEFORE INSERT OR UPDATE ON blog
FOR EACH ROW
EXECUTE FUNCTION normalize_blog_tags();
