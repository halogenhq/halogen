<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\EditAction;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends \Halogen\Resource<Post> */
final class FeedPostResource extends Resource
{
    protected string $model = Post::class;

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required()->maxLength(20),
            TextInput::make($post->fee)->nullable()->visibleFor('viewFee'),
            Select::enum($post->status)->required(),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title)->searchable()->sortable(),
            TextColumn::make($post->status)->sortable(),
        ])->recordActions([EditAction::make()]);
    }

    public function api(Columns $post): ApiAccess
    {
        return ApiAccess::read()->update()->withoutFields([$post->status])->description('The posts of the blog.');
    }

    public function ai(Columns $post): AiAccess
    {
        return AiAccess::read()->update()->withoutFields([$post->status]);
    }
}
