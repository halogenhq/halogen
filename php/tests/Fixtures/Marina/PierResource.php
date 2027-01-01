<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Marina;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\ProgressEntry;
use Halogen\Entries\SparklineEntry;
use Halogen\Entries\TextEntry;
use Halogen\Files\NamedImage;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Interval;
use Halogen\Table\ImageColumn;
use Halogen\Table\ProgressColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\SparklineColumn;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Auth;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Pier> */
final class PierResource extends Resource
{
    protected string $model = Pier::class;

    public function recordTitle(Columns $pier): Column
    {
        return $pier->name;
    }

    public function form(Columns $pier): Form
    {
        return Form::make([
            TextInput::make($pier->name)->required(),
            TextInput::make($pier->berths)->numeric()->visibleFor('viewBerths'),
            TextInput::make($pier->notes)->nullable()->defaultUsing(fn (): string => 'By '.(Auth::user()?->getAuthIdentifierName() ?? 'nobody')),
            ProgressEntry::make($pier->taken)->max($pier->berths),
        ])->disabledWhen(field($pier->name)->eq('Closed')->or(field($pier->taken)->gt(100)));
    }

    public function infolist(Columns $pier): Infolist
    {
        return Infolist::make([
            TextEntry::make($pier->name),
            ProgressEntry::make($pier->taken)->max($pier->berths)->lowerIsBetter(),
            ProgressEntry::make($pier->depth)->maxValue(40)->color(Color::Info)->thresholds([50 => Color::Warning]),
            ProgressEntry::count($pier->boats)->maxUsing(fn (Pier $pier): ?int => $pier->name === 'Dry' ? null : 10),
            ProgressEntry::sum($pier->boats->weight)->maxValue(1000),
            SparklineEntry::trend($pier->boats->moored_at)->per(Interval::Month)->last(3),
            SparklineEntry::trend($pier->wardens->created_at)->last(2),
            SparklineEntry::loaded('tides', Tides::of(...))->placeholder('No gauge'),
            ImageEntry::loaded('photos', $this->photos(...)),
            Section::make('Notes')->lazy()->schema([TextEntry::make($pier->notes)]),
        ]);
    }

    public function table(Columns $pier): Table
    {
        return Table::make([
            TextColumn::make($pier->name)->sortable()->searchable(),
            ProgressColumn::make($pier->taken)->max($pier->berths)->sortable()->placeholder('Unknown'),
            ProgressColumn::count($pier->boats)->maxUsing(fn (Pier $pier): ?int => $pier->name === 'Dry' ? null : 10)
                ->descriptionUsing(fn (Pier $pier): ?string => $pier->name === 'Dry' ? 'No limit' : null)->tooltipUsing(fn (): string => 'Boats moored here'),
            ProgressColumn::sum($pier->boats->weight)->maxValue(1000),
            SparklineColumn::trend($pier->boats->moored_at)->per(Interval::Month)->last(3)->color(Color::Info),
            SparklineColumn::loaded('tides', Tides::of(...))->placeholder('No gauge'),
            ImageColumn::loaded('photos', $this->photos(...))->limit(3),
        ])
            ->filters([
                TernaryFilter::query('full')->queryUsing(fn (Builder $query, bool $isFull): Builder => $query->whereColumn('taken', $isFull ? '=' : '!=', 'berths')),
                SelectFilter::make($pier->berths)->options([4 => 'Four', 8 => 'Eight']),
            ])
            ->tabs([Tab::make('All'), Tab::make('Busy')->queryUsing(fn (Builder $query): Builder => $query->where('taken', '>', 0))])
            ->recordActions([EditAction::make(), DeleteAction::make()]);
    }

    /**
     * @param  Collection<int, Pier>  $piers
     * @return iterable<int, list<NamedImage>>
     */
    private function photos(Collection $piers): iterable
    {
        return $piers->where('name', '!=', 'Dry')->mapWithKeys(fn (Pier $pier): array => [$pier->id => [new NamedImage($pier->name, '/pier.jpg', 'Photo by Ada Lovelace'), new NamedImage('Depths.pdf')]]);
    }
}
