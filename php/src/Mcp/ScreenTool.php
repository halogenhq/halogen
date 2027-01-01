<?php

declare(strict_types=1);

namespace Halogen\Mcp;

use Closure;
use Halogen\Ai\Program;
use Halogen\Ai\Tools\ShownComponents;
use Halogen\Ai\Tools\Tool;
use Halogen\Ai\Tools\Toolbox;
use Halogen\Ai\Tools\ToolError;
use Halogen\Ai\Tools\ToolReply;
use Halogen\Http\Catalog;
use Halogen\I18n\FormattingLocale;
use Halogen\I18n\Timezone;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\Map;
use Halogen\Schema\McpScreen;
use Halogen\Schema\McpScreenPanel;
use Halogen\Schema\RecordView;
use Halogen\Schema\ScreenPartData;
use Halogen\Schema\ScreenPartKind;
use Halogen\Schema\ScreenPartView;
use Halogen\Schema\ScreenRecordData;
use Halogen\Schema\ScreenTableData;
use Halogen\Schema\ScreenView;
use Halogen\Schema\TableWidgetData;
use Halogen\Screens\CardParts;
use Halogen\Screens\Fault;
use Halogen\Screens\ReadPart;
use Halogen\Screens\ScreenSchema;
use Halogen\Screens\ShownFigure;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Http\Request;

/**
 * The tool that shows a table, figures or a record as a card in the chat of a client that draws one.
 *
 * @internal
 */
final readonly class ScreenTool
{
    public const string NAME = 'show-screen';

    private const string META = 'halogenhq.dev/screen';

    private const string DESCRIPTION = 'Shows the user a card in the chat with up to three parts: a table of records, figures or a record. Read what you need with the other tools first, then call this once, for the answer that is worth looking at. A part carries a query, never data: a `resource` with what its list takes, as describe-resources gives it. A table takes `per_page` up to 10 and the `columns` to show. A figure is an `aggregate` over a `column`, which `count` needs none of, and one with a `date` column covers its last `days`. A record takes its `key`. The card shows the values, so say what they mean rather than list them again. A fault names its path, such as `parts[1].date`: correct that part and call this again.';

    private const int PARTS = 3;

    // Claude gives a card no result past about 150,000 characters.
    private const int LONGEST_ANSWER = 140_000;

    private Toolbox $tools;

    public function __construct(private Program $program, private PanelDefinition $panel)
    {
        $this->tools = app(Toolbox::class, ['program' => $program]);
    }

    /** @return array<string, mixed>|null Null for a caller that reads no records. */
    public function definition(): ?array
    {
        $slugs = [];
        foreach ($this->tools->offered() as [$tool, $of]) {
            $slugs = in_array($tool, [Tool::ListRecords, Tool::GetRecord], true) ? [...$slugs, ...$of] : $slugs;
        }

        return $slugs === [] ? null : [
            'name' => self::NAME,
            'title' => 'Show a screen',
            'description' => self::DESCRIPTION,
            'inputSchema' => ScreenSchema::ofCard(self::PARTS, CardParts::ROWS, array_values(array_unique($slugs))),
            'annotations' => ['readOnlyHint' => true, 'idempotentHint' => true, 'openWorldHint' => false],
            '_meta' => ['ui' => ['resourceUri' => ScreenDocument::current($this->panel)->uri()]],
        ];
    }

    /**
     * @param  array<mixed>  $sent
     * @return array<string, mixed>
     *
     * @throws ToolError
     */
    public function call(array $sent): array
    {
        return $this->tools->telling(self::NAME, null, fn (): array => $this->card($sent), fn (array $answer): int => Toolbox::recordsIn($answer['structuredContent']));
    }

    /**
     * @param  array<mixed>  $sent
     * @return array<string, mixed>
     */
    private function card(array $sent): array
    {
        $faults = ScreenSchema::faultsOfCard($sent, self::PARTS, CardParts::ROWS);
        /** @var array<string, mixed> $sent */
        $screen = $faults === [] ? $this->tools->cards()->read($sent) : null;
        $faults = $screen->faults ?? $faults;
        if ($screen === null || $faults !== []) {
            throw new ToolError('invalid', 'The screen isn\'t valid. '.implode(' ', array_map(fn (Fault $fault): string => "{$fault->path}: {$fault->message}", $faults)), ['faults' => $faults]);
        }
        $tenant = app(CurrentTenant::class)->get();
        $panelUrl = rtrim($tenant === null ? $this->panel->url() : $this->panel->tenantUrl($tenant), '/');
        $first = array_find($screen->parts, fn (?ReadPart $part): bool => ($part->pageUrl ?? $part->listUrl ?? null) !== null);
        $view = $screen->view($first->pageUrl ?? $first->listUrl ?? $panelUrl, strval(...));
        $data = $read = [];
        foreach ($screen->parts as $at => $part) {
            if ($part?->data === null) {
                continue;
            }
            [$drawn, $figures] = ($part->data)(new Request);
            if ($drawn instanceof ScreenPartData) {
                $data[$at] = $drawn;
                $read[$at] = ['path' => "parts[{$at}]", 'type' => $part->kind->value, ...($part->notDrawn === [] ? [] : ['notDrawn' => $part->notDrawn]), ...self::told($drawn, $figures)];
            }
        }

        return $this->fitted($view, $data, $read, fn (ScreenView $view, array $data): McpScreen => new McpScreen(
            data: new Map($data),
            panel: new McpScreenPanel($this->panel->brand(), FormattingLocale::current(), Catalog::current()->locale, Timezone::current(), $panelUrl),
            readAt: now()->toRfc3339String(),
            screen: $view,
            v: ScreenDocument::current($this->panel)->build,
        ));
    }

    /**
     * The answer without the parts that would make it too long, the last ones first.
     *
     * @param  array<int, ScreenPartData>  $data
     * @param  array<int, array<string, mixed>>  $read
     * @param  Closure(ScreenView, array<int, ScreenPartData>): McpScreen  $screen
     * @return array<string, mixed>
     */
    private function fitted(ScreenView $view, array $data, array $read, Closure $screen): array
    {
        while (true) {
            $answer = [
                ...ToolAnswer::of(ToolReply::of('what the card shows', ['title' => $view->title, 'parts' => array_values($read)])),
                '_meta' => [self::META => $screen($view, $data)],
            ];
            $last = array_key_last($data);
            if ($last === null || mb_strlen(json_encode($answer, JSON_THROW_ON_ERROR)) <= self::LONGEST_ANSWER) {
                return $answer;
            }
            $notice = new ScreenPartView(ScreenPartKind::Notice, text: Catalog::current()->message('screens.part.too_large'));
            $view = new ScreenView(array_values(array_replace($view->parts, [$last => $notice])), $view->title, $view->description, $view->url);
            $read[$last] = ['path' => "parts[{$last}]", 'error' => 'Too large for a card: ask for fewer columns or records.'];
            unset($data[$last]);
        }
    }

    /**
     * What the model reads of a part.
     *
     * @param  list<ShownFigure>  $figures
     * @return array<string, mixed>
     */
    private static function told(ScreenPartData $drawn, array $figures): array
    {
        return match (true) {
            $drawn instanceof ScreenTableData => ['figures' => $figures, 'records' => self::rows($drawn->table)],
            $drawn instanceof ScreenRecordData => ['record' => self::attributes($drawn->record)],
            default => ['figures' => $figures],
        };
    }

    /** @return list<array<string, mixed>> */
    private static function rows(TableWidgetData $table): array
    {
        $columns = $table->resource->table->columns;
        $names = array_filter(array_column((array) json_decode((string) json_encode($columns), true), 'name'), is_string(...));
        $labels = ShownComponents::in($columns, $names);
        $rows = [];
        foreach ($table->records->items() as $row) {
            $key = $row->attributes[$table->resource->recordRouteKeyName] ?? null;
            $rows[] = ['key' => is_scalar($key) ? (string) $key : null, 'attributes' => (object) $labels->labelled(array_intersect_key($row->attributes, array_flip($names)))];
        }

        return $rows;
    }

    /** @return array<string, mixed> */
    private static function attributes(RecordView $view): array
    {
        $key = $view->record->attributes[$view->resource->recordRouteKeyName] ?? null;
        $told = array_filter($view->record->attributes, fn (string $name): bool => ! str_starts_with($name, '$'), ARRAY_FILTER_USE_KEY);

        return [
            'resource' => $view->resource->slug,
            'key' => is_scalar($key) ? (string) $key : null,
            ...($view->record->title === Absent::Property ? [] : ['title' => $view->record->title]),
            'attributes' => (object) ShownComponents::in($view->resource->infolist, array_keys($told))->labelled($told),
        ];
    }
}
