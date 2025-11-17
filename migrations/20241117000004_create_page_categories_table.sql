-- Create page_categories junction table for many-to-many relationship
CREATE TABLE IF NOT EXISTS page_categories (
    page_id UUID NOT NULL REFERENCES pages(id) ON DELETE CASCADE,
    category_id UUID NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (page_id, category_id)
);

-- Create indexes for faster lookups
CREATE INDEX idx_page_categories_page_id ON page_categories(page_id);
CREATE INDEX idx_page_categories_category_id ON page_categories(category_id);
