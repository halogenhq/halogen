<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Schema\Icon;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/** @extends Action<Media, NoInput> */
final class DownloadMedia extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Download'))->icon(Icon::Download)->downloads();
    }

    public function handle(Media $media): ActionResult
    {
        return ActionResult::download($media->toResponse(request()));
    }
}
