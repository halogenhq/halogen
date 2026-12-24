<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Halogen\Ai\Tools\ToolError;
use Halogen\Assistant\Model\ModelTool;
use Halogen\PanelResources;
use Halogen\Schema\ScreenOutput;
use Illuminate\Http\Request;

/**
 * The assistant's tool that shows the user a screen.
 *
 * @internal
 */
final readonly class ScreenTool
{
    public const string NAME = 'show-screen';

    /** @param string $conversation Its ID, empty before its first message. */
    public function __construct(private ScreenReader $reader, private PanelResources $resources, private string $conversation) {}

    public function definition(): ModelTool
    {
        return new ModelTool(
            self::NAME,
            'Shows the user a screen of up to 12 parts: tables, figures, charts, records, the widgets that the panel offers, and text. A part names a resource and a query as list-records takes them, never data: the panel reads each part as the user, and answers with the figures that the screen shows, which your answer quotes as they are. A fault names its path, such as `parts[1].date`: correct that part and show the screen again.',
            ScreenSchema::input($this->reader->widgets()),
        );
    }

    /**
     * Refuses a screen with a fault whole.
     *
     * @param  array<string, mixed>  $sent
     * @return array{array{url: string, parts: list<array{path: string, type: string, figures: list<ShownFigure>}>}, ScreenOutput} What the model reads, and what the browser draws.
     *
     * @throws ToolError
     */
    public function show(string $call, array $sent): array
    {
        $screen = $this->reader->read($sent);
        if ($screen->faults !== []) {
            throw new ToolError('invalid', 'The screen isn\'t valid. '.implode(' ', array_map(fn (Fault $fault): string => "{$fault->path}: {$fault->message}", $screen->faults)), ['faults' => $screen->faults]);
        }
        $at = ['conversation' => $this->conversation, 'call' => $call];
        $url = $this->resources->route('assistant.calls.screen', $at);
        $parts = [];
        foreach ($screen->parts as $index => $part) {
            if ($part?->data !== null) {
                $parts[] = ['path' => "parts[{$index}]", 'type' => $part->kind->value, 'figures' => $part->hasFigures() ? ($part->data)(new Request)[1] : []];
            }
        }

        return [['url' => $url, 'parts' => $parts], new ScreenOutput($screen->view($url, fn (int $part): string => "{$url}/{$part}"))];
    }
}
