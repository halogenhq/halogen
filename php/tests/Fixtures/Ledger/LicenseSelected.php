<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Ledger;

use Halogen\Action\ActionChange;
use Halogen\Action\BulkAction;
use Halogen\Action\Fail;
use Halogen\Action\Input;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Post> */
final class LicenseSelected extends BulkAction
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): void
    {
        $this->changed(ActionChange::make('rights_holder', 'Rights holder', null, $record->title));
        if ($record->title === 'Failing') {
            throw new Fail('The agency is closed.');
        }
    }
}
