<?php

declare(strict_types=1);

namespace Acme\TagManager;

// #region extending/publish-a-plugin/model-of-the-application
use Halogen\Panel;
use Halogen\Plugin;
use Illuminate\Database\Eloquent\Model;

final readonly class TagManager implements Plugin
{
    /** @param class-string<Model&TagModel> $model */
    private function __construct(public string $model) {}

    /** @param class-string<Model&TagModel> $model */
    public static function make(string $model): self
    {
        return new self($model);
    }

    public function id(): string
    {
        return 'tag-manager';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->resources([TagResource::class]);
    }
}
// #endregion extending/publish-a-plugin/model-of-the-application
