<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Closure;
use Halogen\Assistant\Fields;
use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Halogen\Schema\ScreenPartKind;
use Halogen\Schema\ScreenPartView;
use Halogen\Schema\ScreenPartWidth;
use Halogen\Schema\ScreenView;

/**
 * A screen for one viewer, with a fault for each part that they can't read.
 *
 * @internal
 */
final readonly class ReadScreen
{
    /**
     * @param  Fields  $screen  The contract's `Screen`.
     * @param  list<ReadPart|null>  $parts  Null for one with a fault.
     * @param  list<Fault>  $faults
     */
    public function __construct(private Fields $screen, public array $parts, public array $faults) {}

    /**
     * What a part names that is gone or closed to the viewer stays out of the notice in its place.
     *
     * @param  Closure(int): string  $dataUrl
     */
    public function view(string $url, Closure $dataUrl, ?string $title = null): ScreenView
    {
        $views = [];
        foreach ($this->screen->each('parts') as $at => $part) {
            $read = $this->parts[$at] ?? null;
            $width = ScreenPartWidth::tryFrom($part->text('width')) ?? Absent::Property;
            $views[] = match (true) {
                $read === null => new ScreenPartView(ScreenPartKind::Notice, text: Catalog::current()->message('screens.part.unavailable'), width: $width),
                $read->data === null => new ScreenPartView(ScreenPartKind::Text, text: $part->text('text'), width: $width),
                default => new ScreenPartView(
                    $read->kind,
                    component: $read->component ?? Absent::Property,
                    dataUrl: $dataUrl($at),
                    heading: $part->textOr('heading') ?? $read->heading ?? Absent::Property,
                    listUrl: $read->listUrl ?? Absent::Property,
                    width: $width,
                ),
            };
        }

        return new ScreenView($views, $title ?? $this->screen->text('title'), $this->screen->textOr('description') ?? Absent::Property, $url);
    }
}
