<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\User;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;

/**
 * Makes the statements of the whole staff on the queue, which the auditors ask for at the end of the year.
 *
 * @extends ResourceAction<User, NoInput>
 */
final class DownloadAllFeeStatements extends ResourceAction
{
    public function ability(): string
    {
        return 'viewFees';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Download all fee statements'))->icon(Icon::Download)->downloads()->queued();
    }

    public function handle(): ActionResult
    {
        return (new DownloadFeeStatements)->handle(User::query()->get());
    }
}
