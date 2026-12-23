<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Post;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Gate;

/** @extends Action<Post, CopyCategoryInput> */
final class CopyCategoryToSelected extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Copy category to selected'))
            ->pastLabel(__('Copied the category to other posts'))
            ->icon(Icon::FolderInput)
            ->requiresConfirmation()
            ->modalDescription(__("The selected posts take this post's category and subcategory."))
            ->modalSubmitActionLabel(__('Copy category'))
            ->accessSelectedRecords(CopyCategoryInput::class, fn (Columns $input): Column => $input->posts)
            ->visibleUsing(fn (Post $post): bool => $post->category_id !== null);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $posts = Post::query()->where('publication_id', $record->publication_id)->whereKey($input->posts)->whereKeyNot($record->id)->lockForUpdate()->get();
        [$copied, $skipped] = $posts->partition(fn (Post $post): bool => Gate::allows('update', $post));
        $copied->each(fn (Post $post): bool => $post->forceFill(['category_id' => $record->category_id, 'subcategory_id' => $record->subcategory_id])->save());

        return ActionResult::success($skipped->isEmpty()
            ? __('Copied the category to :copied posts.', ['copied' => $copied->count()])
            : __('Copied the category to :copied posts; you may not edit :skipped.', ['copied' => $copied->count(), 'skipped' => $skipped->count()]));
    }
}
