<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use BackedEnum;
use Illuminate\Database\Eloquent\Casts\AsArrayObject;
use Illuminate\Database\Eloquent\Casts\AsCollection;
use Illuminate\Database\Eloquent\Casts\AsEnumArrayObject;
use Illuminate\Database\Eloquent\Casts\AsEnumCollection;
use Illuminate\Support\Str;

enum ValueKind: string
{
    case Text = 'text';
    case Number = 'a number';
    case Boolean = 'a boolean';
    case Date = 'a date';
    case Json = 'JSON';

    // Null where the cast doesn't tell, as a class of the host's own doesn't.
    public static function ofCast(string $cast): ?self
    {
        if (is_a($cast, BackedEnum::class, true)) {
            return self::Text;
        }

        if (array_any([AsArrayObject::class, AsCollection::class, AsEnumArrayObject::class, AsEnumCollection::class], fn (string $class): bool => is_a(explode(':', $cast)[0], $class, true))) {
            return self::Json;
        }

        return match (explode(':', strtolower(Str::chopStart($cast, 'encrypted:')))[0]) {
            'string', 'encrypted', 'hashed' => self::Text,
            'int', 'integer', 'real', 'float', 'double', 'decimal' => self::Number,
            'bool', 'boolean' => self::Boolean,
            'date', 'datetime', 'immutable_date', 'immutable_datetime', 'timestamp', 'custom_datetime', 'immutable_custom_datetime' => self::Date,
            'array', 'json', 'object', 'collection', 'json:unicode' => self::Json,
            default => null,
        };
    }

    /**
     * Null where the engine's type doesn't tell.
     *
     * @param  array{type_name: string, type: string}  $column
     */
    public static function ofColumn(array $column): ?self
    {
        if ($column['type'] === 'tinyint(1)') {
            return self::Boolean;
        }

        return match (strtolower($column['type_name'])) {
            'bool', 'boolean' => self::Boolean,
            'bpchar', 'char', 'varchar', 'tinytext', 'text', 'mediumtext', 'longtext', 'uuid', 'citext' => self::Text,
            'tinyint', 'smallint', 'mediumint', 'int', 'integer', 'bigint', 'int2', 'int4', 'int8', 'numeric', 'decimal', 'float', 'float4', 'float8', 'double', 'real' => self::Number,
            'date', 'datetime', 'timestamp', 'timestamptz' => self::Date,
            'json', 'jsonb' => self::Json,
            default => null,
        };
    }
}
