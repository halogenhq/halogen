<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Closure;
use Halogen\Ai\Program;
use Illuminate\Contracts\Container\Container;

/**
 * The panel's tools for AI, each a door into the panel's own reads, writes and actions for the user of the program.
 *
 * @internal
 */
final readonly class Toolbox
{
    private Reach $reach;

    private Seals $seals;

    public function __construct(private Container $container, Program $program)
    {
        $this->reach = $container->make(Reach::class, ['program' => $program]);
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

    /**
     * @param  array<mixed>  $sent
     * @param  Closure(): bool  $approved  Whether the user said yes to the call, which a tool asks past the gates of its resource.
     */
    public function call(Tool $tool, array $sent, Closure $approved): ToolReply
    {
        $asked = Arguments::of($tool, $sent);
        $with = ['reach' => $this->reach, 'seals' => $this->seals];

        return match ($tool) {
            Tool::DescribeResources => $this->container->make(Descriptions::class, ['reach' => $this->reach])->answer($asked),
            Tool::RunAction => $this->container->make(RunTool::class, ['reach' => $this->reach])->run($asked, $approved),
            Tool::ListRecords => $this->container->make(RecordTools::class, $with)->list($asked),
            Tool::GetRecord => $this->container->make(RecordTools::class, $with)->get($asked),
            Tool::SearchRecords => $this->container->make(RecordTools::class, $with)->search($asked),
            Tool::CreateRecord => $this->container->make(RecordTools::class, $with)->create($asked),
            Tool::UpdateRecord => $this->container->make(RecordTools::class, $with)->update($asked),
            Tool::DeleteRecord => $this->container->make(RecordTools::class, $with)->delete($asked, $approved),
        };
    }
}
