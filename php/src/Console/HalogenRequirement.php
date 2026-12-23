<?php

declare(strict_types=1);

namespace Halogen\Console;

use Composer\InstalledVersions;
use Illuminate\Support\Facades\Process;

/**
 * What a package requires of Halogen: the release that the application runs, or its commit between two releases.
 *
 * @internal
 */
final readonly class HalogenRequirement
{
    /** @param string|null $commit Of the monorepo, where the application runs a checkout of it. */
    private function __construct(public string $constraint, public ?string $commit = null) {}

    public static function installed(): self
    {
        return self::of((string) InstalledVersions::getPrettyVersion('halogen/halogen'), InstalledVersions::getReference('halogen/halogen'), dirname(__DIR__, 2));
    }

    public static function of(string $version, ?string $reference, string $directory): self
    {
        if (preg_match('/^v?(\d+\.\d+)(?:\.\d+)*(-(?:alpha|beta|rc)[.\d]*)?$/i', $version, $found) === 1) {
            // `^0.7` leaves out a release before 0.7.0.
            return new self('^'.(isset($found[2]) ? ltrim($version, 'v') : $found[1]));
        }
        $git = Process::path($directory)->run(['git', 'rev-parse', '--show-prefix', 'HEAD']);
        [$prefix, $commit] = [...explode("\n", $git->successful() ? trim($git->output()) : ''), ''];
        if ($prefix === 'php/') {
            return new self('dev-main', $commit);
        }
        $branch = str_starts_with($version, 'dev-') || str_ends_with($version, '-dev') ? $version : 'dev-main';

        return new self(preg_match('/^[0-9a-f]{40}$/D', (string) $reference) === 1 ? "{$branch}#{$reference}" : $branch);
    }
}
