<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum BuiltinColumnName: string
{
    case TextColumn = 'TextColumn';
    case IconColumn = 'IconColumn';
    case ImageColumn = 'ImageColumn';
    case ColorColumn = 'ColorColumn';
    case ToggleColumn = 'ToggleColumn';
    case CheckboxColumn = 'CheckboxColumn';
    case SelectColumn = 'SelectColumn';
    case TextInputColumn = 'TextInputColumn';
    case ProgressColumn = 'ProgressColumn';
    case SparklineColumn = 'SparklineColumn';
}
