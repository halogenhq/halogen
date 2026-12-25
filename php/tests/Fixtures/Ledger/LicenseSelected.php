<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Ledger;

use Halogen\Action\ActionChange;
use Halogen\Action\BulkAction;
use Halogen\Action\Fail;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends BulkAction<Post> */
final class LicenseSelected extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function handle(Post $record): void
    {
        $this->changed(ActionChange::make('rights_holder', 'Rights holder', null, $record->title));
        if ($record->title === 'Failing') {
            throw new Fail('The agency is closed.');
        }
    }
}
