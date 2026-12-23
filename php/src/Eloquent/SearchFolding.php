<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Connection;
use Normalizer;
use Pdo\Sqlite;
use WeakMap;

/**
 * The folding of case and accents that SQLite has none of, as a function of its SQL.
 *
 * @internal
 */
final class SearchFolding
{
    // The letters that Unicode doesn't take apart, as `unaccent` and the other engines' collations read them.
    private const array LETTERS = ['đ' => 'd', 'ð' => 'd', 'ħ' => 'h', 'ı' => 'i', 'ł' => 'l', 'ø' => 'o', 'ŧ' => 't', 'æ' => 'ae', 'œ' => 'oe'];

    private const string NAME = 'halogen_fold';

    /** @var WeakMap<Sqlite, true>|null */
    private static ?WeakMap $known = null;

    /** The name of the function, or null for a connection that isn't PHP's own, which takes none. */
    public static function on(Connection $connection): ?string
    {
        self::$known ??= new WeakMap;
        foreach ([$connection->getPdo(), $connection->getReadPdo()] as $pdo) {
            if (! $pdo instanceof Sqlite) {
                return null;
            }
            if (! isset(self::$known[$pdo])) {
                $pdo->createFunction(self::NAME, fn (mixed $value): ?string => is_scalar($value) ? self::fold((string) $value) : null, 1, Sqlite::DETERMINISTIC);
                self::$known[$pdo] = true;
            }
        }

        return self::NAME;
    }

    public static function fold(string $text): string
    {
        if (mb_check_encoding($text, 'ASCII')) {
            return strtolower($text);
        }
        $letters = Normalizer::normalize($text, Normalizer::FORM_D);
        // Text that isn't UTF-8 compares as it is.
        $letters = is_string($letters) ? preg_replace('/[\x{0300}-\x{036F}]/u', '', $letters) : null;

        return $letters === null ? $text : strtr(mb_convert_case($letters, MB_CASE_FOLD, 'UTF-8'), self::LETTERS);
    }
}
