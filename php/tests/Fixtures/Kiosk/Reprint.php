<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Kiosk;

use Halogen\Action\Action;
use Halogen\Action\Definition;

/** @extends Action<Flyer> */
final class Reprint extends Action
{
    public function __construct(private readonly FlyerStore $flyers) {}

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->undoable();
    }

    public function handle(Flyer $flyer): null
    {
        $printed = clone $flyer;
        $printed->copies += 100;
        $this->flyers->update($flyer->name, $printed, $this->flyers->version($flyer));

        return null;
    }
}
