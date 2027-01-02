<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\PageAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Tests\Fixtures\Campus\Cover;

/** @extends PageAction<Cover> */
final class Attach extends PageAction
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(Cover::class, fn (Columns $input): array => [FileUpload::make($input->cover)->disk('local')->directory('covers')->image()]);
    }

    public function handle(Cover $input): ActionResult
    {
        return ActionResult::success('Attached.');
    }
}
