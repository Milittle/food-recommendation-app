-- 创建用户偏好表
CREATE TABLE user_preferences (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    dietary_restrictions TEXT[] DEFAULT '{}',
    preferred_cuisines TEXT[] DEFAULT '{}',
    spice_level INTEGER DEFAULT 3 CHECK (spice_level >= 1 AND spice_level <= 5),
    calorie_target INTEGER CHECK (calorie_target > 0),
    budget_range INTEGER CHECK (budget_range >= 1 AND budget_range <= 5),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(user_id)
);

-- 创建索引
CREATE INDEX idx_user_preferences_user_id ON user_preferences(user_id);
CREATE INDEX idx_user_preferences_spice_level ON user_preferences(spice_level);
CREATE INDEX idx_user_preferences_budget_range ON user_preferences(budget_range);

-- 创建更新时间触发器
CREATE TRIGGER update_user_preferences_updated_at
    BEFORE UPDATE ON user_preferences
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();