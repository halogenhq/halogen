<?php

declare(strict_types=1);

namespace Halogen\DevMcp;

use Composer\InstalledVersions;
use Halogen\DevMcp\Tools\DescribeResource;
use Halogen\DevMcp\Tools\Doctor;
use Halogen\DevMcp\Tools\ListResources;
use Halogen\DevMcp\Tools\PageSchema;
use Halogen\DevMcp\Tools\ReadDoc;
use Halogen\DevMcp\Tools\SearchDocs;
use Laravel\Mcp\Server;

/**
 * The server of `halogen:mcp`, which tells a coding agent about the application's panels and the docs of this version.
 *
 * @internal
 */
final class DevServer extends Server
{
    public const string HANDLE = 'halogen';

    /** @var list<class-string<DevTool>> */
    public const array TOOLS = [SearchDocs::class, ReadDoc::class, ListResources::class, DescribeResource::class, PageSchema::class, Doctor::class];

    protected string $name = self::HANDLE;

    protected array $capabilities = [self::CAPABILITY_TOOLS => ['listChanged' => false]];

    /** Whether the application runs where a developer works on it. */
    public static function isOpen(): bool
    {
        return app()->environment(['local', 'testing']);
    }

    protected function boot(): void
    {
        $definition = app(Definition::class);
        $this->version = InstalledVersions::getPrettyVersion('halogen/halogen') ?? 'dev';
        // The host may register the server itself.
        [$this->instructions, $this->tools] = self::isOpen()
            ? [$definition->instructions, self::TOOLS]
            : [$definition->closed, []];
    }
}
