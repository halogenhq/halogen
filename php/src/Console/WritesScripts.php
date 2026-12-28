<?php

declare(strict_types=1);

namespace Halogen\Console;

/** @internal */
trait WritesScripts
{
    use WritesFiles;

    /**
     * Adds what `package.json` lacks of the scripts, and says what is left to a person.
     *
     * @param  array<string, string>  $scripts
     * @param  string|null  $build  The one that builds the panel's files, which each build of the application then runs too.
     * @param  list<string>  $packages  What the scripts need.
     */
    private function writeScripts(array $scripts, ?string $build, array $packages): void
    {
        $path = $this->laravel->basePath('package.json');
        $source = $this->files->exists($path) ? $this->files->get($path) : null;
        $written = PackageScripts::add($source, $scripts, $build);
        if ($written->contents !== $source) {
            $this->put('package.json', $written->contents);
        }
        $missing = $written->missing($packages);
        $notes = $missing === [] ? [] : ['Install what the scripts need with [npm install --save-dev '.implode(' ', $missing).'].'];
        if ($build !== null) {
            $notes[] = "Build the panel's files with [npm run {$build}]".($written->chained === [] ? '.' : ', which [package.json] also runs at the end of ['.implode('] and [', $written->chained).'].');
        }
        foreach ($written->unchained as $name) {
            $notes[] = "Add [&& npm run {$build}] to the end of the [{$name}] script in [package.json], since a build of the application empties [public/build].";
        }
        if ($notes !== []) {
            $this->components->bulletList($notes);
        }
    }
}
