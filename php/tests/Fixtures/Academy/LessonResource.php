<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Closure;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\HasNavigationBadge;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Lesson> */
final class LessonResource extends Resource implements HasNavigationBadge
{
    /** @var (Closure(Columns<Lesson>): Table)|null */
    public static ?Closure $table = null;

    protected string $model = Lesson::class;

    public function parentRelationship(Columns $lesson): Relation
    {
        return $lesson->course;
    }

    public function recordTitle(Columns $lesson): Column
    {
        return $lesson->title;
    }

    public function navigationIcon(): Icon
    {
        return Icon::BookOpen;
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $left = $this->scopedQuery()->where('done', false)->count();

        return $left === 0 ? null : new NavigationBadge((string) $left);
    }

    public function globalSearch(Columns $lesson): GlobalSearch
    {
        return GlobalSearch::make([$lesson->title]);
    }

    public function isRestorable(): bool
    {
        return true;
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::edit(), SubNavigationPage::page(HandoutPage::class)];
    }

    public function form(Columns $lesson): Form
    {
        return Form::make([
            TextInput::make($lesson->title)->required()->maxLength(120),
            TextInput::make($lesson->slug)->required()->alphaDash()->maxLength(60),
            Select::relationship($lesson->companion->title)->nullable(),
            FileUpload::make($lesson->handout)->disk('local')->directory('handouts')->image()->maxSize(100),
        ]);
    }

    public function table(Columns $lesson): Table
    {
        return self::$table !== null ? (self::$table)($lesson) : Table::make([TextColumn::make($lesson->title)->searchable()->sortable()])
            ->recordActions([EditAction::make(), Finish::class, DeleteAction::make()])
            ->toolbarActions([DeleteBulkAction::make()]);
    }
}
