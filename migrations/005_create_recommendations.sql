-- 创建推荐表
CREATE TABLE recommendations (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    food_id UUID NOT NULL REFERENCES foods(id) ON DELETE CASCADE,
    score DECIMAL(5,4) NOT NULL CHECK (score >= 0.0 AND score <= 1.0),
    algorithm_type VARCHAR(50) NOT NULL DEFAULT 'hybrid',
    context JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    is_viewed BOOLEAN DEFAULT FALSE,
    is_interacted BOOLEAN DEFAULT FALSE
);

-- 创建索引
CREATE INDEX idx_recommendations_user_id ON recommendations(user_id);
CREATE INDEX idx_recommendations_food_id ON recommendations(food_id);
CREATE INDEX idx_recommendations_score ON recommendations(score);
CREATE INDEX idx_recommendations_algorithm ON recommendations(algorithm_type);
CREATE INDEX idx_recommendations_created_at ON recommendations(created_at);
CREATE INDEX idx_recommendations_user_score ON recommendations(user_id, score DESC);
CREATE INDEX idx_recommendations_context ON recommendations USING GIN(context);