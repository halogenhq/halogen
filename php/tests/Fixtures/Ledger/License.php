<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Ledger;

use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post> */
final class License extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['title' => 'Licensed'])->save();
        $this->changed(ActionChange::make('title', 'Rights holder', null, 'Thanh Ha'));
        $this->changed(ActionChange::make('licence_key', 'Licence key', 'old-key', 'new-key')->secret());

        return ActionResult::success('Licensed.');
    }
}
