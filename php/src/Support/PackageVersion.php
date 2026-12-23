<?php

declare(strict_types=1);

namespace Halogen\Support;

use Composer\InstalledVersions;
use ReflectionClass;

/** @internal */
final class PackageVersion
{
    /** That of the Composer package whose directory holds the object's class, or null for one of the application's own. */
    public static function holding(object $shipped): ?string
    {
        $file = (string) (new ReflectionClass($shipped))->getFileName();
        $holder = null;
        $length = 0;
        foreach (InstalledVersions::getInstalledPackages() as $package) {
            $path = InstalledVersions::getInstallPath($package);
            $path = $path === null ? false : realpath($path);
            if ($path !== false && str_starts_with($file, $path.DIRECTORY_SEPARATOR) && strlen($path) > $length) {
                [$holder, $length] = [$package, strlen($path)];
            }
        }

        return $holder === null || $holder === InstalledVersions::getRootPackage()['name'] ? null : InstalledVersions::getPrettyVersion($holder);
    }
}
