<?php

declare(strict_types=1);

use Halogen\Widgets\CustomWidget;
use Symfony\Component\Finder\Finder;

/** @param ReflectionClass<object>|ReflectionMethod $declared */
function isInternal(ReflectionClass|ReflectionMethod $declared): bool
{
    return str_contains((string) $declared->getDocComment(), '@internal');
}

/** @return Generator<int, ReflectionClass<object>> */
function publicClasses(): Generator
{
    $package = dirname(__DIR__);
    foreach (['Halogen' => 'src', 'Halogen\React' => 'react/src', 'Halogen\Svelte' => 'svelte/src', 'Halogen\Vue' => 'vue/src'] as $namespace => $directory) {
        foreach (Finder::create()->files()->name('*.php')->notName('functions.php')->in("{$package}/{$directory}") as $file) {
            /** @var class-string $name */
            $name = $namespace.'\\'.strtr(substr($file->getRelativePathname(), 0, -4), '/', '\\');
            $class = new ReflectionClass($name);
            if (! isInternal($class)) {
                yield $class;
            }
        }
    }
}

// CI's check of breaking changes, and an editor, read the mark of each method alone.
it('marks a method as internal where the one that it overrides is', function (): void {
    $unmarked = [];
    foreach (publicClasses() as $class) {
        $parents = array_filter([$class->getParentClass(), ...$class->getInterfaces()]);
        foreach ($class->getMethods(ReflectionMethod::IS_PUBLIC | ReflectionMethod::IS_PROTECTED) as $method) {
            if ($method->class !== $class->name || isInternal($method)) {
                continue;
            }
            foreach ($parents as $parent) {
                if ($parent->hasMethod($method->name) && isInternal($parent->getMethod($method->name))) {
                    $unmarked[] = "{$class->name}::{$method->name}";
                    break;
                }
            }
        }
    }

    // A custom widget is the application's own, which writes these two.
    expect($unmarked)->toBe([CustomWidget::class.'::component', CustomWidget::class.'::isLoadedWhenVisible']);
});
