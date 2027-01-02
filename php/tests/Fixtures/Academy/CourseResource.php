<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Closure;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\Table\Lens;
use Halogen\Table\SelectFilter;
use Halogen\Table\Sort;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Course> */
class CourseResource extends Resource
{
    /** @var (Closure(Columns<Course>): Table)|null */
    public static ?Closure $table = null;

    /** @var (Closure(Columns<Course>): Table)|null */
    public static ?Closure $lens = null;

    /** Who opens the lens by length, or null for everyone who lists the courses. */
    public static ?string $lensAbility = null;

    public static bool $checksVersions = true;

    protected string $model = Course::class;

    public function tenantOwnershipRelationship(Columns $course): Relation
    {
        return $course->publication;
    }

    public function recordTitle(Columns $course): Column
    {
        return $course->title;
    }

    public function globalSearch(Columns $course): GlobalSearch
    {
        return GlobalSearch::make([$course->title]);
    }

    public function isRestorable(): bool
    {
        return true;
    }

    public function hasVersionCheck(): bool
    {
        return self::$checksVersions;
    }

    public function form(Columns $course): Form
    {
        return Form::make([
            TextInput::make($course->title)->required()->maxLength(120),
            TextInput::make($course->stage)->readOnly(),
            FileUpload::make($course->cover)->disk('local')->directory('covers')->image()->maxSize(100),
        ]);
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::view(), SubNavigationPage::edit(), SubNavigationPage::resource(LessonResource::class), SubNavigationPage::page(InvitePage::class), SubNavigationPage::page(OutlinePage::class)];
    }

    public function lenses(Columns $course): array
    {
        $byLength = Lens::make('by-length')
            ->table(fn (): Table => Table::make([TextColumn::make($course->title)]))
            ->queryUsing(fn (Builder $query) => $query->orderByRaw('length(title)'));

        return [
            Lens::make('open-courses')
                ->table(fn (): Table => self::$lens !== null ? (self::$lens)($course) : Table::make([
                    TextColumn::make($course->title)->searchable(),
                    TextColumn::count($course->lessons),
                ])
                    ->filters([SelectFilter::make($course->stage)->options(['open' => 'Open'])->multiple()])
                    ->defaultSortBy([Sort::count($course->lessons)])
                    ->recordActions([Rename::class])
                    ->toolbarActions([DeleteBulkAction::make()]))
                // Ungrouped, it would reach every tenant's.
                ->queryUsing(fn (Builder $query) => $query->where('stage', 'open')->orWhere('title', 'Go')),
            self::$lensAbility === null ? $byLength : $byLength->visibleFor(self::$lensAbility),
        ];
    }

    public function relationManagers(): array
    {
        return [CourseLessons::class];
    }

    public function table(Columns $course): Table
    {
        return self::$table !== null ? (self::$table)($course) : Table::make([TextColumn::make($course->title)->searchable()->sortable(), TextColumn::make($course->stage), TextColumn::make($course->cover)->sortable()])
            ->filters([TrashedFilter::make()])
            ->recordActions([EditAction::make(), Open::class, Close::class, Reopen::class, DeleteAction::make(), ForceDeleteAction::make()])
            ->toolbarActions([OpenSelected::class, DeleteBulkAction::make(), RestoreBulkAction::make(), ForceDeleteBulkAction::make()]);
    }
}
