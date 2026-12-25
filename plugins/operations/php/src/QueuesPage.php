<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;
use Halogen\Schema\Icon;

/**
 * What waits and runs on each queue.
 *
 * @extends Page<NoInput>
 */
final class QueuesPage extends Page
{
    use PlacedByPlugin;

    protected string $data = NoInput::class;

    public function slug(): string
    {
        return 'queues';
    }

    public function title(): string
    {
        return __('Queues');
    }

    public function ability(): string
    {
        return 'viewOperations';
    }

    public function navigationIcon(): Icon
    {
        return Icon::Layers;
    }

    public function navigationSort(): int
    {
        return 1;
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
