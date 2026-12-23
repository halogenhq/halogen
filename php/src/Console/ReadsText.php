<?php

declare(strict_types=1);

namespace Halogen\Console;

/** @internal */
trait ReadsText
{
    private function textArgument(string $name): string
    {
        $value = $this->argument($name);

        return is_string($value) ? $value : '';
    }

    private function textOption(string $name): ?string
    {
        $value = $this->option($name);

        return is_string($value) ? $value : null;
    }
}
