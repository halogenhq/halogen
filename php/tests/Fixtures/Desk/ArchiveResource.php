<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\DateFilter;
use Halogen\Table\IconColumn;
use Halogen\Table\ImageColumn;
use Halogen\Table\QueryFilter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Sort;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Post> */
final class ArchiveResource extends Resource
{
    private const array SECTIONS = ['rust' => 'Rust', 'go' => 'Go'];

    protected string $model = Post::class;

    public function slug(): string
    {
        return 'archive';
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function form(Columns $post): Form
    {
        return Form::make([]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title)->sortable()->description($post->status)->urlUsing(fn (Post $post): string => $post->featured ? "java\tscript:alert(1)" : "/blog/{$post->id}"),
            TextColumn::make($post->fee)->visibleFor('viewFee'),
            TextColumn::make($post->settings)->list(),
            TextColumn::make($post->featured)->hidden(),
            TextColumn::computed('byline', fn (Post $post): string => "{$post->title}, {$post->created_at?->year}")->sortableBy($post->status, $post->title)->searchableBy($post->title),
            TextColumn::computed('pay', fn (Post $post): string => $post->fee === null ? 'Unpaid' : 'Paid')->description($post->fee)->sortableBy($post->fee),
            TextColumn::count($post->comments)->sortable(),
            TextColumn::sum($post->comments->id),
            TextColumn::avg($post->comments->id),
            TextColumn::max($post->comments->created_at)->dateTime(),
            TextColumn::min($post->comments->id),
            IconColumn::exists($post->comments),
            ImageColumn::relationship($post->author->email)->decorative(),
        ])
            ->searchable([$post->id, $post->author->name, $post->fee])
            ->filters([
                DateFilter::make($post->published_at)->time(),
                DateFilter::make($post->created_at),
                QueryFilter::make('discussed')->queryUsing(fn (Builder $query) => $query->has('comments')->orWhere('title', 'Pinned')),
                TernaryFilter::query('long')->queryUsing(fn (Builder $query, bool $isLong) => $query->where('fee', $isLong ? '>=' : '<', 100)),
                TernaryFilter::nullable($post->fee)->name('paid'),
                SelectFilter::query('section')->multiple()
                    ->searchResultsUsing(fn (string $search): array => array_filter(self::SECTIONS, fn (string $label): bool => $search === '' || stripos($label, $search) !== false))
                    ->optionLabelsUsing(fn (array $sections): array => array_intersect_key(self::SECTIONS, array_flip($sections)))
                    ->queryUsing(function (Builder $query, array $sections): void {
                        foreach ($sections as $section) {
                            $query->orWhereLike('title', "{$section}%");
                        }
                    }),
            ])
            ->tabs([
                Tab::make('all')->badgeCount(),
                Tab::make('drafts')->filter($post->status, Status::Draft)->icon(Icon::Pencil)->badgeCount()->badgeColor(Color::Warning),
                Tab::make('unpublished')->filter($post->published_at, null)->filter($post->status, [Status::Draft, Status::InReview]),
                Tab::make('discussed')->queryUsing(fn (Builder $query) => $query->has('comments')->orWhere('title', 'Pinned'))->badgeCount(),
                Tab::make('unpaid')->filter($post->fee, null),
            ])
            ->defaultTab('all')
            ->paginated([2, 3])
            ->defaultPaginationPageOption(3)
            ->maxSelectableRecords(3)
            ->selectCurrentPageOnly()
            ->simplePaginate()
            ->poll(30)
            ->pollingToggle()
            ->emptyStateHeading('Nothing here yet')
            ->emptyStateDescription('Published posts end up here.')
            ->emptyStateIcon(Icon::Archive)
            ->defaultSortBy([Sort::descending($post->title), Sort::ascending($post->id)]);
    }
}
