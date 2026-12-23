<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Support\Str;

/** @internal */
trait NamesPanel
{
    private function panelId(): string
    {
        return $this->textOption('panel') ?? 'admin';
    }

    private function panel(): ?PanelDefinition
    {
        return array_find($this->laravel->make(Panels::class)->all(), fn (PanelDefinition $panel): bool => $panel->id === $this->panelId());
    }

    /** The ability of the panel itself, which a page and its action start from. */
    private function panelAbility(): string
    {
        return $this->panel()->access ?? "open-{$this->panelId()}";
    }

    private function inPanel(string $rootNamespace, string $directory): string
    {
        return $rootNamespace.'\\'.Str::studly($this->panelId())."\\{$directory}";
    }
}
