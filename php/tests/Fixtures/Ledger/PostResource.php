<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Ledger;

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Desk\Publish;
use Halogen\Tests\Fixtures\Desk\PublishSelected;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    protected string $model = Post::class;

    /** The fee, which not everyone sees, sorts the stories of one title apart. */
    public function recordTitleUsing(Model $record): string
    {
        return $record->fee === null ? $record->title : "{$record->title} ({$record->fee})";
    }

    public function isRestorable(): bool
    {
        return true;
    }

    public function formLocked(Model $record): ?string
    {
        return $record->title === 'Printed' ? 'It went to print.' : null;
    }

    /** The desk files a story once, whoever sends it again. */
    public function createRecord(Model $record, array $inputs): Model
    {
        return Post::query()->where('title', $record->title)->first() ?? parent::createRecord($record->forceFill(['author_id' => Auth::id()]), $inputs);
    }

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required()->maxLength(120),
            Select::enum($post->status),
            TextInput::make($post->fee)->numeric()->visibleFor('viewFee'),
            DateTimePicker::make($post->published_at),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([TextColumn::make($post->title)])->recordActions([Publish::class, License::class, DeleteAction::make()])->toolbarActions([PublishSelected::class, LicenseSelected::class, DeleteBulkAction::make()]);
    }
}
