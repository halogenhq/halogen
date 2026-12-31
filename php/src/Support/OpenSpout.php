<?php

declare(strict_types=1);

namespace Halogen\Support;

use Composer\InstalledVersions;

/**
 * The installed `openspout/openspout`, which writes and reads Excel workbooks.
 *
 * @internal
 */
final readonly class OpenSpout
{
    private const string PACKAGE = 'openspout/openspout';

    // The first release that bounds what a crafted workbook makes it allocate (GHSA-pq3h-25qj-3r5g), and the time that it takes (GHSA-2fvc-2hc6-3v92).
    private const string REQUIRED = '5.21.0';

    public function __construct(public ?string $version) {}

    public static function installed(): self
    {
        return new self(InstalledVersions::isInstalled(self::PACKAGE) ? InstalledVersions::getVersion(self::PACKAGE) ?? 'unknown' : null);
    }

    /** Why it neither writes nor reads a workbook, or null where it does. */
    public function problem(): ?string
    {
        return match (true) {
            $this->version === null => 'an Excel workbook needs OpenSpout: run `composer require '.self::PACKAGE.'`.',
            version_compare($this->version, self::REQUIRED, '<') => 'an Excel workbook needs '.self::PACKAGE.' '.self::REQUIRED." or later, and [{$this->version}] is installed. CSV works with any.",
            default => null,
        };
    }
}
