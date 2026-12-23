<?php

declare(strict_types=1);

namespace Halogen\Console;

use Illuminate\Console\GeneratorCommand;
use Illuminate\Support\Str;

final class ClusterMakeCommand extends GeneratorCommand
{
    use NamesPanel, ReadsText, ResolvesStubs;

    protected $signature = 'make:halogen-cluster
    {name : The cluster, such as Website}
    {--panel=admin : The ID of the panel whose directory the cluster goes to}
    {--f|force : Replace the cluster if it exists}';

    protected $description = 'Create a cluster, which gathers resources and pages under one item of the sidebar';

    protected $type = 'Cluster';

    public function handle(): ?bool
    {
        if (parent::handle() === false) {
            return false;
        }
        $this->components->bulletList(["Return [{$this->qualifyClass($this->getNameInput())}::class] from the cluster() of each resource and page that it gathers."]);

        return null;
    }

    protected function getStub(): string
    {
        return $this->stubPath('cluster');
    }

    protected function getNameInput(): string
    {
        return Str::finish(Str::studly($this->textArgument('name')), 'Cluster');
    }

    protected function getDefaultNamespace($rootNamespace): string
    {
        return $this->inPanel($rootNamespace, 'Clusters');
    }

    /** @return array<string, string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['name' => 'What should the cluster be named?'];
    }
}
