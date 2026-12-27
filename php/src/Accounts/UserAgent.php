<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Schema\DeviceKind;

/**
 * The names that a browser's user agent gives itself and its system. The rules are those of `conformance/vectors/user-agents.json`.
 *
 * @internal
 */
final readonly class UserAgent
{
    /** @var array<string, list<string>> In this order, since most browsers name Chrome and Safari too. */
    public const array BROWSERS = [
        'Edge' => ['Edg/', 'EdgA/', 'EdgiOS/'],
        'Opera' => ['OPR/', 'OPT/'],
        'Samsung Internet' => ['SamsungBrowser/'],
        'Firefox' => ['Firefox/', 'FxiOS/'],
        'Chrome' => ['Chrome/', 'CriOS/'],
        'Safari' => ['Safari/'],
    ];

    /** @var array<string, array{DeviceKind, list<string>}> In this order, since Android names Linux too. */
    public const array SYSTEMS = [
        'iOS' => [DeviceKind::Mobile, ['iPhone', 'iPad', 'iPod']],
        'Android' => [DeviceKind::Mobile, ['Android']],
        'Windows' => [DeviceKind::Desktop, ['Windows']],
        'ChromeOS' => [DeviceKind::Desktop, ['CrOS']],
        'macOS' => [DeviceKind::Desktop, ['Macintosh']],
        'Linux' => [DeviceKind::Desktop, ['Linux']],
    ];

    private function __construct(public ?string $browser, public ?string $system, public ?DeviceKind $kind) {}

    public static function read(string $agent): self
    {
        // An application's view of a page names Safari's engine without a version.
        $browser = array_find_key(self::BROWSERS, fn (array $tokens, string $name): bool => self::names($agent, $tokens) && ($name !== 'Safari' || str_contains($agent, 'Version/')));
        $system = array_find_key(self::SYSTEMS, fn (array $system): bool => self::names($agent, $system[1]));

        return new self($browser, $system, $system === null ? null : self::SYSTEMS[$system][0]);
    }

    /** @param list<string> $tokens */
    private static function names(string $agent, array $tokens): bool
    {
        return array_any($tokens, fn (string $token): bool => str_contains($agent, $token));
    }
}
