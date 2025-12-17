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

-- Define application user table holding authentication credentials and profile data
CREATE TABLE IF NOT EXISTS user (
    id UUID PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    password TEXT NOT NULL,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Define nested comment table linked to blog posts and supporting threaded replies
CREATE TABLE IF NOT EXISTS comment (
    id UUID PRIMARY KEY,
    blog_id UUID NOT NULL,
    parent_id UUID,
    content TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT fk_comment_blog
        FOREIGN KEY (blog_id) REFERENCES blog(id)
        ON DELETE CASCADE,
    CONSTRAINT fk_comment_parent
        FOREIGN KEY (parent_id) REFERENCES comment(id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_comment_blog_id ON comment (blog_id);
CREATE INDEX IF NOT EXISTS idx_comment_parent_id ON comment (parent_id);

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

-- comment 表触发器
-- Recreate comment trigger after clearing any existing definition
DROP TRIGGER IF EXISTS set_comment_updated_at ON comment;
CREATE TRIGGER set_comment_updated_at
BEFORE UPDATE ON comment
FOR EACH ROW
EXECUTE FUNCTION set_updated_at_timestamp();

-- user 表触发器
-- Reset user trigger before applying the latest trigger logic
DROP TRIGGER IF EXISTS set_user_updated_at ON user;
CREATE TRIGGER set_user_updated_at
BEFORE UPDATE ON user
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

CREATE TABLE IF NOT EXISTS refresh_token (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL, -- 对应你的用户ID
    token VARCHAR NOT NULL,   -- 实际的 Refresh Token 字符串 (最好存 Hash，这里为了演示存明文)
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT fk_user_id FOREIGN KEY (user_id) REFERENCES user(id)
);

-- 索引，加快查询速度
CREATE INDEX IF NOT EXISTS idx_refresh_token ON refresh_tokens(token);
