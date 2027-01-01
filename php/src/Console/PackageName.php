<?php

declare(strict_types=1);

namespace Halogen\Console;

use Illuminate\Support\Str;

/**
 * What a plugin goes by as a package. Halogen's own takes no vendor.
 *
 * @internal
 */
final readonly class PackageName
{
    /** The class's name in kebab case, such as `link-checker`. */
    public string $kebab;

    /** The repository's and the npm package's, such as `acme-halogen-link-checker`. */
    public string $repository;

    /** Packagist's, such as `acme/halogen-link-checker`. */
    public string $package;

    public string $namespace;

    /** Unique among the plugins of a panel, and the namespace of its files. */
    public string $id;

    /** @param string $class Such as `LinkChecker`. */
    public function __construct(public string $class, ?string $vendor)
    {
        $this->kebab = Str::kebab($class);
        $vendor = $vendor === null ? '' : Str::kebab(Str::studly($vendor));
        $this->repository = ltrim("{$vendor}-halogen-{$this->kebab}", '-');
        $this->package = $vendor === '' ? "halogen/{$this->kebab}" : "{$vendor}/halogen-{$this->kebab}";
        $this->namespace = Str::studly($vendor === '' ? 'halogen' : $vendor)."\\{$class}";
        $this->id = $vendor === '' ? $this->kebab : $this->repository;
    }
}
