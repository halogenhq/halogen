<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Action\ResourceAction;
use Halogen\Ai\Program;
use Halogen\Records\Exposed;
use Halogen\Records\InsufficientScope;
use Halogen\Screens\ScreenReader;
use Illuminate\Contracts\Container\Container;
use Throwable;

/**
 * The panel's tools for AI, each a door into the panel's own reads, writes and actions for the user of the program.
 *
 * @internal
 */
final readonly class Toolbox
{
    private Reach $reach;

    private Seals $seals;

    /** @param list<class-string<ResourceAction<*, *>>>|null $panelActions Those that the caller opens, or null for the MCP server's. */
    public function __construct(private Container $container, Program $program, ?array $panelActions = null)
    {
        $this->reach = $container->make(Reach::class, ['program' => $program, 'panelActions' => $panelActions]);
        $this->seals = $container->make(Seals::class, ['program' => $program]);
    }

    /**
     * Those that the program reaches, each with the resources that it applies to.
     *
     * @return list<array{Tool, list<string>, bool}> With whether it may destroy something.
     */
    public function offered(): array
    {
        $slugs = [];
        $panel = $this->reach->panelActions();
        $destroys = array_any($panel, fn (array $opened): bool => $this->reach->confirms($opened[0], $opened[1]));
        foreach ($this->reach->resources() as $slug => $at) {
            foreach ($this->reach->tools($at) as $tool) {
                $slugs[$tool->value][] = $slug;
            }
            $destroys = $destroys || $this->reach->relations($at) !== [] || array_any($this->reach->actions($at), fn ($action): bool => $this->reach->confirms($at->resource, $action));
        }
        $offered = [];
        foreach (Tool::cases() as $tool) {
            if (isset($slugs[$tool->value]) || $panel !== [] && in_array($tool, [Tool::DescribeResources, Tool::RunAction], true)) {
                $offered[] = [$tool, $slugs[$tool->value] ?? [], $tool === Tool::DeleteRecord || $tool === Tool::RunAction && $destroys];
            }
        }

        return $offered;
    }

    /** @param array<mixed> $sent */
    public function call(Tool $tool, array $sent, Approval $approval): ToolReply
    {
        try {
            return $this->answer($tool, Arguments::of($tool, $sent), $approval);
        } catch (Throwable $failure) {
            throw $this->advised($tool, $sent, $failure);
        }
    }

    /**
     * An error with what the model corrects the call by, from the tools that the program is offered alone.
     *
     * @param  array<mixed>  $sent
     */
    private function advised(Tool $tool, array $sent, Throwable $failure): Throwable
    {
        $error = $failure instanceof InsufficientScope ? null : ToolError::of($failure);
        $slug = $sent['resource'] ?? null;
        if ($error === null || ! is_string($slug)) {
            return $failure;
        }
        $at = $this->resource($slug);
        $tools = $at === null ? [] : $this->reach->tools($at);
        if ($error->error === 'not_found' && ! in_array($tool, $tools, true)) {
            $open = array_keys(array_filter($this->reach->resources(), fn (Exposed $one): bool => in_array($tool, $this->reach->tools($one), true)));

            return $open === [] ? $failure : $error->saying(" {$tool->value} takes `".implode('`, `', $open).'`.');
        }
        if ($error->error === 'not_found' && ! $failure instanceof ToolError) {
            $finds = array_filter([
                in_array(Tool::SearchRecords, $tools, true) ? 'search-records finds a record by its words' : null,
                in_array(Tool::ListRecords, $tools, true) ? "list-records lists those of `{$slug}`" : null,
            ]);

            return $finds === [] ? $failure : $error->saying(' '.implode(', and ', $finds).'.');
        }
        $isOfSchema = is_array($error->details['fields'] ?? null) && array_diff(array_keys($error->details['fields']), ['cursor', 'version']) !== [];

        return $isOfSchema && in_array(Tool::DescribeResources, $tools, true) ? $error->saying(" describe-resources says what `{$slug}` takes.") : $failure;
    }

    private function answer(Tool $tool, Arguments $asked, Approval $approval): ToolReply
    {
        $with = ['reach' => $this->reach, 'seals' => $this->seals];

        return match ($tool) {
            Tool::DescribeResources => $this->container->make(Descriptions::class, ['reach' => $this->reach])->answer($asked),
            Tool::RunAction => $this->container->make(RunTool::class, ['reach' => $this->reach])->run($asked, $approval),
            Tool::ListRecords => $this->container->make(RecordTools::class, $with)->list($asked),
            Tool::GetRecord => $this->container->make(RecordTools::class, $with)->get($asked),
            Tool::SearchRecords => $this->container->make(RecordTools::class, $with)->search($asked),
            Tool::CreateRecord => $this->container->make(RecordTools::class, $with)->create($asked, $approval),
            Tool::UpdateRecord => $this->container->make(RecordTools::class, $with)->update($asked, $approval),
            Tool::DeleteRecord => $this->container->make(RecordTools::class, $with)->delete($asked, $approval),
        };
    }

    public function screens(): ScreenReader
    {
        return $this->container->make(ScreenReader::class, ['reach' => $this->reach]);
    }

    /** What a screen in the program's own chat reads. */
    public function cards(): ScreenReader
    {
        return $this->container->make(ScreenReader::class, ['reach' => $this->reach, 'isCard' => true]);
    }

    /**
     * The resources that the program reads or writes.
     *
     * @return array<string, Exposed> By slug.
     */
    public function reached(): array
    {
        return array_filter($this->reach->resources(), fn (Exposed $at): bool => $this->reach->tools($at) !== []);
    }

    public function resource(string $slug): ?Exposed
    {
        return $this->reach->resources()[$slug] ?? null;
    }

    /** What the user calls an action, whose resource is null for one of the panel's. */
    public function actionLabel(?string $slug, string $name): ?string
    {
        if ($slug === null) {
            $opened = $this->reach->openedOfPanel()[$name] ?? null;

            return $opened === null ? null : $this->reach->labelOf($opened[0], $opened[1]);
        }
        $at = $this->resource($slug);
        $action = $at === null ? null : $this->reach->actions($at)[$name] ?? null;

        return $at === null || $action === null ? null : $this->reach->labelOf($at->resource, $action);
    }

    /** @return array{string, string|null} A record's title, or its key where the user doesn't read it, and the page where they open it. */
    public function named(string $slug, string $key): array
    {
        $at = $this->resource($slug);

        return $at === null || $at->resource->parentResource() !== null ? [$key, null] : $this->container->make(WriteCards::class)->titleOf($at, $key);
    }

    public function forms(): FormTools
    {
        return $this->container->make(FormTools::class, ['reach' => $this->reach]);
    }
}
