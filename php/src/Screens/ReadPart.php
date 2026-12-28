<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Closure;
use Halogen\Schema\ScreenPartData;
use Halogen\Schema\ScreenPartKind;
use Illuminate\Http\Request;

/**
 * A part that its viewer may read, whose data its own request computes.
 *
 * @internal
 */
final readonly class ReadPart
{
    /**
     * @param  (Closure(Request): array{ScreenPartData|array<string, mixed>, list<ShownFigure>})|null  $data  Null for a text.
     * @param  string|null  $component  What draws a widget of the host's.
     * @param  string|null  $listUrl  The list with a table's query.
     * @param  string|null  $heading  A widget's own, where the part has none.
     * @param  string|null  $pageUrl  The page of a record.
     * @param  list<string>  $notDrawn  The columns that a card's table was asked for and has no code to draw.
     */
    public function __construct(public ScreenPartKind $kind, public ?Closure $data = null, public ?string $component = null, public ?string $listUrl = null, public ?string $heading = null, public ?string $pageUrl = null, public array $notDrawn = []) {}

    /** Whether the model reads the figures that it shows. */
    public function hasFigures(): bool
    {
        return in_array($this->kind, [ScreenPartKind::Table, ScreenPartKind::Stats, ScreenPartKind::Chart], true);
    }
}
