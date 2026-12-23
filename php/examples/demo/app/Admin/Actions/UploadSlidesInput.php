<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Halogen\Action\Input;

/** The decks that the speakers send after the meetup, with the names they had on their computers. */
final readonly class UploadSlidesInput implements Input
{
    /**
     * @param  list<string>  $slides
     * @param  array<string, string>  $slide_names
     */
    public function __construct(public array $slides, public array $slide_names = []) {}
}
