<?php

declare(strict_types=1);

namespace Halogen\Tests\Contract;

use CuyZ\Valinor\Mapper\Tree\Message\MessageBuilder;
use CuyZ\Valinor\Mapper\TreeMapper;
use CuyZ\Valinor\MapperBuilder;
use Halogen\Schema;

/**
 * The PHP type of each definition, by the contract's file. A file is here once every definition in it has a type or a
 * reason to have none.
 */
final class Wire
{
    public const array TYPES = [
        'catalog' => [
            'Catalog' => Schema\Map::class.'<string>',
        ],
        'errors' => [
            'Problem' => Schema\Problem::class,
            'ProblemError' => Schema\ProblemError::class,
            'ValidationErrors' => Schema\Map::class.'<string>',
        ],
        'icons' => [
            'Icon' => Schema\Icon::class.'|'.Schema\CustomIcon::class,
            'IconAlias' => Schema\IconAlias::class,
            'IconElement' => 'array{string, '.Schema\Map::class.'<string>}',
            'IconNode' => 'list<array{string, '.Schema\Map::class.'<string>}>',
            'IconNodes' => Schema\Map::class.'<list<array{string, '.Schema\Map::class.'<string>}>>',
            'LucideIcon' => Schema\Icon::class,
        ],
        'query' => [
            'CalendarView' => Schema\CalendarView::class,
            'FilterValue' => Schema\FilterValue::class,
            'ListLayout' => Schema\ListLayout::class,
            'SavedView' => Schema\SavedView::class,
            'SavedViewWrite' => Schema\SavedViewWrite::class,
            'SavedViews' => Schema\SavedViews::class,
            'SortLevel' => Schema\SortLevel::class,
            'TableDensity' => Schema\TableDensity::class,
            'TableLayout' => Schema\TableLayout::class,
            'TableQuery' => Schema\TableQuery::class,
            'TableState' => Schema\TableState::class,
        ],
        'records' => [
            'BoardColumnRecords' => Schema\BoardColumnRecords::class,
            'BulkActionNames' => Schema\Map::class.'<list<string>>',
            'BulkActionRun' => Schema\BulkActionRun::class,
            'ColumnSummaries' => Schema\Map::class.'<'.Schema\ColumnSummary::class.'>',
            'FileUrls' => Schema\Map::class.'<'.Schema\Map::class.'<string>>',
            'Outcome' => Schema\Outcome::class,
            'RecordAbilities' => Schema\Map::class.'<list<'.Schema\RecordAbility::class.'>>',
            'RecordAbility' => Schema\RecordAbility::class,
            'RecordGroup' => Schema\RecordGroup::class,
            'RecordKey' => 'int|string',
            'RecordNavigation' => Schema\RecordNavigation::class,
            'RecordOutcome' => Schema\RecordOutcome::class,
            'RecordUrls' => Schema\Map::class.'<string|null>',
            'RecordVersion' => 'int|string',
            'RecordVersions' => Schema\Map::class.'<int|string>',
            'ResourceRecord' => Schema\ResourceRecord::class,
            'TableSummaries' => Schema\TableSummaries::class,
        ],
        'uploads' => [
            'FileFieldValue' => 'string|list<string>|null',
            'UploadToken' => Schema\UploadToken::class,
        ],
    ];

    public const array UNTYPED = [
        'errors' => [
            'ErrorResponse' => "Laravel's exception handler writes it.",
            'PrecognitionHeaders' => 'Headers.',
            'UndoHeaders' => 'Headers.',
            'ValidationErrorResponse' => "Laravel's exception handler writes it.",
        ],
        'icons' => [
            'LucideVersion' => 'A constant of the contract, which no value carries.',
        ],
        'query' => [
            'FilterParam' => 'Read from the query string.',
            'GroupParam' => 'Read from the query string.',
            'QueryBuilderRule' => 'Read from the query string.',
            'SortParam' => 'Read from the query string.',
            'TableQueryString' => 'Read from the query string.',
        ],
        'records' => [
            'BulkSelection' => "BulkActionRun's own properties.",
        ],
        'uploads' => [
            'UploadRequest' => 'Read from the query string.',
            'UploadTarget' => 'Read from the query string.',
        ],
    ];

    // What the server adds to a record's attributes, under keys that start with `$`.
    private const array ADDED = [
        'title' => 'string',
        'cells' => Schema\Map::class.'<'.Schema\CellState::class.'>',
        'locales' => Schema\Map::class.'<string>',
        'maxValues' => Schema\Map::class.'<int|float|string>',
        'peeks' => Schema\Map::class.'<string>',
    ];

    private static ?TreeMapper $mapper = null;

    /**
     * What a value becomes once the type of its definition has read it and written it back.
     *
     * @param  string  $ref  Such as `query.schema.json#/$defs/SavedView`.
     */
    public static function roundTrip(string $ref, mixed $value): mixed
    {
        $type = (string) self::typeOf($ref);
        // A record's attributes stay as they were decoded, since an array can't tell an empty object from an empty list.
        $read = $type === Schema\ResourceRecord::class && is_object($value)
            ? self::record(get_object_vars($value))
            : self::map($type, $value);

        return json_decode(self::encode($read));
    }

    public static function typeOf(string $ref): ?string
    {
        [$file, $name] = explode('.schema.json#/$defs/', $ref);

        return self::TYPES[$file][$name] ?? null;
    }

    public static function same(mixed $a, mixed $b): bool
    {
        if (is_object($a) && is_object($b) || is_array($a) && is_array($b)) {
            $a = (array) $a;
            $b = (array) $b;

            return count($a) === count($b)
                && array_all($a, fn (mixed $value, int|string $key): bool => array_key_exists($key, $b) && self::same($value, $b[$key]));
        }

        // PHP decodes 1 and 1.0 as two types, and JSON has one number.
        return $a === $b || (is_int($a) || is_float($a)) && (is_int($b) || is_float($b)) && $a == $b;
    }

    private static function encode(mixed $value): string
    {
        return json_encode($value, JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION);
    }

    private static function mapper(): TreeMapper
    {
        /** @var list<pure-callable(): mixed> $constructors */
        $constructors = [self::customColor(...), self::customIcon(...), self::filterValue(...), self::record(...)];

        return self::$mapper ??= (new MapperBuilder)
            ->allowPermissiveTypes()
            ->registerConstructor(...$constructors)
            ->mapper();
    }

    public static function customColor(string $name): Schema\CustomColor
    {
        return new Schema\CustomColor(self::customName($name));
    }

    public static function customIcon(string $name): Schema\CustomIcon
    {
        return new Schema\CustomIcon(self::customName($name));
    }

    /**
     * A map and a list are both arrays to the mapper.
     *
     * @param  string|array<mixed>  $value
     */
    public static function filterValue(string|array $value): Schema\FilterValue
    {
        /** @var string|array<string|array<mixed>> $value */
        if (is_array($value) && ! array_is_list($value)) {
            return new Schema\FilterValue(new Schema\Map(array_map(self::filterValue(...), $value)));
        }

        /** @var string|list<string> $value */
        return new Schema\FilterValue($value);
    }

    private static function customName(string $name): string
    {
        return str_starts_with($name, 'custom:')
            ? substr($name, strlen('custom:'))
            : throw MessageBuilder::newError('{source_value} is no custom name.')->build();
    }

    /** @param array<mixed> $attributes */
    public static function record(array $attributes): Schema\ResourceRecord
    {
        $added = [];
        foreach (self::ADDED as $name => $type) {
            if (array_key_exists("\${$name}", $attributes)) {
                $added[$name] = self::map($type, $attributes["\${$name}"]);
                unset($attributes["\${$name}"]);
            }
        }

        /** @var array<string, mixed> $attributes */
        /** @var array{title?: string, cells?: Schema\Map<Schema\CellState>, locales?: Schema\Map<string>, maxValues?: Schema\Map<int|float|string>, peeks?: Schema\Map<string>} $added */
        return new Schema\ResourceRecord($attributes, ...$added);
    }

    private static function map(string $type, mixed $value): mixed
    {
        return self::mapper()->map($type, json_decode(self::encode($value), true));
    }
}
