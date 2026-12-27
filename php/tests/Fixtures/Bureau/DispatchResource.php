<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Bureau;

use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Auth;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Dispatch> */
final class DispatchResource extends Resource
{
    protected string $model = Dispatch::class;

    public function tenantOwnershipRelationship(Columns $dispatch): Relation
    {
        return $dispatch->publication;
    }

    /** Only an admin finds a secret one. */
    public function query(Builder $query): Builder
    {
        $user = Auth::user();

        return $query->when(! $user instanceof Editor || $user->role !== 'admin', fn (Builder $query) => $query->where('is_secret', false));
    }

    public function recordTitle(Columns $dispatch): Column
    {
        return $dispatch->headline;
    }

    public function hasDiscussions(): bool
    {
        return true;
    }

    /** Its editors discuss the headline and the status with the assistant, where the panel has one. */
    public function ai(Columns $dispatch): AiAccess
    {
        return BureauPanelProvider::$assistant === null ? AiAccess::none() : AiAccess::none()->discussionFields([$dispatch->headline, $dispatch->status]);
    }

    public function form(Columns $dispatch): Form
    {
        return Form::make([
            TextInput::make($dispatch->headline)->required(),
            TextInput::make($dispatch->status),
            RichEditor::make($dispatch->body)->collaborative()->fileAttachmentsDisk('public')->fileAttachmentsDirectory('dispatches')
                ->hiddenWhen(field($dispatch->status)->eq('filed')),
            RichEditor::make($dispatch->memo),
        ]);
    }

    public function table(Columns $dispatch): Table
    {
        return Table::make([TextColumn::make($dispatch->headline)]);
    }
}
