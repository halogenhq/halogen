<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\NoInput;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;
use Halogen\Schema\Icon;

/**
 * What waits and runs on each queue.
 *
 * @extends Page<NoInput>
 */
#[Navigation(icon: Icon::Layers, sort: 1)]
#[Slug('queues')]
final class QueuesPage extends Page
{
    use PlacedByPlugin;

    protected string $data = NoInput::class;

    public function title(): string
    {
        return __('Queues');
    }

    public function ability(): string
    {
        return 'viewOperations';
    }

    public function form(Columns $columns): Form
    {
        return Form::make([]);
    }

    public function headerWidgets(): array
    {
        return [QueueSizes::make()->poll(10)];
    }
}
