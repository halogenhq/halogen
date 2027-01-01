<?php

declare(strict_types=1);

namespace Halogen\Support;

use DateTimeZone;
use Halogen\Schema\CodeKind;
use Halogen\Schema\OptionsSource;

/**
 * The codes of a standard that a select offers.
 *
 * @internal
 *
 * @phpstan-type Lists array{countries: list<string>, currencies: list<string>, languages: list<string>, longerLanguages: array<string, string>, minorUnits: array<string, int>, timeZones: list<string>, timeZoneLinks: list<string>, weekStarts: array<int, string>}
 */
final readonly class Codes
{
    private const string LANGUAGE_TAG = '/^([a-z]{2,3})(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?(-([a-z0-9]{5,8}|[0-9][a-z0-9]{3}))*$/D';

    /**
     * @param  list<string>|null  $only
     * @param  list<string>  $preferred
     */
    public function __construct(private CodeKind $kind, private ?array $only = null, private array $preferred = []) {}

    /** @param list<string> $codes */
    public function only(array $codes): self
    {
        return new self($this->kind, $codes, $this->preferred);
    }

    /** @param list<string> $codes */
    public function preferred(array $codes): self
    {
        return new self($this->kind, $this->only, $codes);
    }

    public function offersAll(): bool
    {
        return $this->only === null;
    }

    /** @return list<string> */
    public function offered(): array
    {
        return $this->only ?? match ($this->kind) {
            CodeKind::TimeZone => self::lists()['timeZones'],
            CodeKind::Country => self::lists()['countries'],
            CodeKind::Currency => self::lists()['currencies'],
            CodeKind::Language => self::lists()['languages'],
        };
    }

    /** @return list<string> The codes that a write takes, which for every time zone are their other names too. */
    public function accepted(): array
    {
        return $this->only === null && $this->kind === CodeKind::TimeZone
            ? [...$this->offered(), ...self::lists()['timeZoneLinks']]
            : $this->offered();
    }

    public function source(): OptionsSource
    {
        return $this->preferred === []
            ? new OptionsSource($this->offered(), $this->kind)
            : new OptionsSource($this->offered(), $this->kind, $this->preferred);
    }

    /** @return list<string> */
    public function problems(): array
    {
        $only = $this->only ?? [];
        $standard = match ($this->kind) {
            CodeKind::TimeZone => 'a time zone of the IANA database',
            CodeKind::Country => 'an ISO 3166-1 country code',
            CodeKind::Currency => 'an ISO 4217 currency code',
            CodeKind::Language => 'a BCP 47 language tag',
        };
        $isKnown = $this->kind === CodeKind::Language
            ? self::isLanguage(...)
            : fn (string $code): bool => in_array($code, (new self($this->kind))->accepted(), true);

        return [
            ...array_map(fn (string $code): string => "offers [{$code}], which isn't {$standard}.", array_values(array_filter($only, fn (string $code): bool => ! $isKnown($code)))),
            ...array_map(fn (string $code): string => "offers [{$code}] twice.", self::repeated($only)),
            ...array_map(fn (string $code): string => "prefers [{$code}], which it doesn't offer.", array_values(array_diff($this->preferred, $this->offered()))),
            ...array_map(fn (string $code): string => "prefers [{$code}] twice.", self::repeated($this->preferred)),
        ];
    }

    public static function isCurrency(string $code): bool
    {
        return in_array($code, self::lists()['currencies'], true);
    }

    private static function isLanguage(string $code): bool
    {
        if (preg_match(self::LANGUAGE_TAG, $code, $parts) !== 1) {
            return false;
        }
        [, $language] = $parts;

        return in_array($language, self::lists()['languages'], true)
            || in_array(substr($language, 1), explode(' ', self::lists()['longerLanguages'][$language[0]] ?? ''), true);
    }

    /**
     * @param  list<string>  $codes
     * @return list<string>
     */
    private static function repeated(array $codes): array
    {
        return array_keys(array_filter(array_count_values($codes), fn (int $count): bool => $count > 1));
    }

    /** The digits of the minor unit that ISO 4217 gives a currency. */
    public static function minorUnits(string $currency): int
    {
        return self::lists()['minorUnits'][$currency] ?? 2;
    }

    /** An amount in the currency's minor unit with its currency, as `19.99 USD` for 1999, or null for what isn't a plain number. */
    public static function amount(string $value, string $currency): ?string
    {
        if (preg_match('/^(-?)(\d+)(?:\.(\d+))?$/D', $value, $parts) !== 1) {
            return null;
        }
        $places = self::minorUnits($currency);
        $whole = str_pad($parts[2], $places + 1, '0', STR_PAD_LEFT);
        $split = strlen($whole) - $places;
        $decimals = substr($whole, $split).rtrim($parts[3] ?? '', '0');

        return $parts[1].substr($whole, 0, $split).($decimals === '' ? '' : ".{$decimals}")." {$currency}";
    }

    /** An amount as plain text in the currency's minor unit, as `1999` for 19.99 USD, or null for what is no exact amount of it. */
    public static function inMinorUnits(string $amount, string $currency): ?string
    {
        if (preg_match('/^(-?)(\d+)(?:\.(\d+))?$/D', $amount, $parts) !== 1) {
            return null;
        }
        $places = self::minorUnits($currency);
        $decimals = rtrim($parts[3] ?? '', '0');
        if (strlen($decimals) > $places) {
            return null;
        }
        $value = ltrim($parts[2].str_pad($decimals, $places, '0'), '0');

        return $value === '' ? '0' : $parts[1].$value;
    }

    /** The day that a locale's calendars start a week on, from 0 for Sunday: that of its region, or of its language's likely one. */
    public static function weekStart(string $locale): int
    {
        preg_match('/^([a-z]+)(-[a-z]{4})?(?:-([a-z]{2}|\d{3}))?(?:-|$)/iD', $locale, $parts);
        [, $language, $script, $region] = $parts + ['', '', '', ''];
        $language = strtolower($language);
        $starts = array_map(fn (string $codes): array => explode(' ', $codes), self::lists()['weekStarts']);
        foreach ($region === '' ? [$language.ucwords(strtolower($script), '-'), $language] : [strtoupper($region)] as $code) {
            $day = array_find_key($starts, fn (array $codes): bool => in_array($code, $codes, true));
            if ($day !== null) {
                return $day;
            }
        }

        return 1;
    }

    /** @return Lists */
    private static function lists(): array
    {
        /** @var Lists|null $lists */
        static $lists = null;
        if ($lists === null) {
            /** @var Lists $lists */
            $lists = json_decode((string) file_get_contents(dirname(__DIR__, 2).'/resources/codes.json'), true, flags: JSON_THROW_ON_ERROR);
            // PHP's own database may be older.
            $known = DateTimeZone::listIdentifiers(DateTimeZone::ALL_WITH_BC);
            $lists['timeZones'] = array_values(array_intersect($lists['timeZones'], $known));
            $lists['timeZoneLinks'] = array_values(array_intersect($lists['timeZoneLinks'], $known));
        }

        return $lists;
    }
}
