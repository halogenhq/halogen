<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Notification;
use Halogen\Schema\Icon;

/** @extends PageAction<PurgeInput> */
final class PurgeCache extends PageAction
{
    public function ability(): string
    {
        return 'change-settings';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Trash)->authorizationTooltip()->schema(PurgeInput::class, fn (Columns $input): array => [
            Select::make($input->store)->options(['pages' => 'Pages', 'images' => 'Images'])->required(),
        ]);
    }

    public function handle(Input $input): ActionResult
    {
        return ActionResult::notify(Notification::make("Purged {$input->store}"));
    }
}
