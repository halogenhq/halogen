<?php

declare(strict_types=1);

namespace Tests\Releases;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;

/** @extends Action<Release, ReleaseVersion> */
final class Tag extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->requiresVersion()
            ->schema(ReleaseVersion::class, fn (Columns $input): array => [TextInput::make($input->version)->required()])
            ->fillUsing(fn (Release $release): ReleaseVersion => new ReleaseVersion($release->version));
    }

    public function handle(Release $release, ReleaseVersion $input): null
    {
        $release->update(['version' => $input->version, 'lock_version' => $release->lock_version + 1]);

        return null;
    }
}
