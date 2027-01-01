<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Doctor\Advisories;
use Halogen\Doctor\Analysis;
use Halogen\Doctor\Checkup;
use Halogen\Doctor\Finding;
use Halogen\Panels;
use Illuminate\Console\Command;
use Illuminate\Http\Client\HttpClientException;
use Illuminate\Support\Str;

/**
 * @phpstan-import-type PanelReport from Checkup
 * @phpstan-import-type PluginReport from Checkup
 */
final class DoctorCommand extends Command
{
    protected $signature = 'halogen:doctor
    {--advisories : Fetch the advisories of Halogen, and warn about each that names its version}
    {--strict : Fail when there is a finding}
    {--json : Print the report as JSON}';

    protected $description = 'Check the panels against the database, the disk and the settings of production';

    public function handle(Panels $panels, Checkup $checkup, Analysis $analysis, Advisories $advisories): int
    {
        if ($panels->all() === []) {
            $this->components->error('The application has no panel: create one with [php artisan halogen:install].');

            return self::FAILURE;
        }
        try {
            $named = $this->option('advisories') ? $advisories->named() : null;
        } catch (HttpClientException $error) {
            $this->components->error("The advisories of Halogen couldn't be fetched from GitHub: {$error->getMessage()}");

            return self::FAILURE;
        }
        ['panels' => $panels, 'problems' => $problems] = $checkup->reports();
        $problems += count($named ?? []);
        // A release installs no development package, so only a developer's machine is asked for one.
        $advice = $this->laravel->environment('local') ? $analysis->advice() : [];
        if ($this->option('json')) {
            $this->line(json_encode(['panels' => $panels, ...($named === null ? [] : ['advisories' => $named]), 'problems' => $problems, ...($advice === [] ? [] : ['analysis' => $advice])], JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE));
        } else {
            array_map($this->print(...), $panels);
            array_map(fn (array $advisory) => $this->components->warn($advisories->line($advisory)), $named ?? []);
            if ($named === null && $this->option('advisories')) {
                $this->components->warn("Halogen {$advisories->version} is no release, so its advisories weren't checked.");
            } elseif ($named === []) {
                $this->components->info("No advisories name Halogen's version.");
            }
            if ($advice !== []) {
                $this->components->info('To check your columns with PHPStan');
                $this->components->bulletList($advice);
            }
            match ($problems) {
                0 => $this->components->success('No problems found.'),
                1 => $this->components->warn('1 problem found.'),
                default => $this->components->warn("{$problems} problems found."),
            };
        }

        return $problems > 0 && $this->option('strict') ? self::FAILURE : self::SUCCESS;
    }

    /** @param PanelReport $report */
    private function print(array $report): void
    {
        $this->components->info("Panel [{$report['id']}]");
        $this->findings($report['findings']);
        $this->rows('Plugins', array_map($this->plugin(...), $report['plugins']));
        $this->rows('Themes', array_map(fn (array $theme): array => [$theme['id'], "contract {$theme['contract']}"], $report['themes']));
        $this->rows('Icon sets', array_map(fn (array $set): array => [$set['id'], ''], $report['iconSets']));
        if (isset($report['contrast'])) {
            $this->components->info('Colors that are hard to read');
            $this->components->bulletList($report['contrast']);
        }
        foreach ($report['resources'] as $resource) {
            $this->rows("Resource [{$resource['slug']}]", array_map(fn (array $policy): array => [$policy['ability'], self::method($policy['method'])], $resource['policy']));
            $this->findings($resource['findings']);
            if (isset($resource['growth'])) {
                $this->components->info("As [{$resource['slug']}] grows");
                $this->components->bulletList($resource['growth']);
            }
        }
        foreach ($report['untranslated'] ?? [] as $untranslated) {
            $this->components->info("Words without a translation in [lang/{$untranslated['locale']}.json]");
            $this->components->bulletList($untranslated['words']);
        }
    }

    // A role keeps `OrderPolicy::view_any`, and the class spells it `viewAny`.
    private static function method(string $name): string
    {
        return Str::beforeLast($name, '::').'::'.Str::camel(Str::afterLast($name, '::'));
    }

    /**
     * @param  PluginReport  $plugin
     * @return array{string, string}
     */
    private function plugin(array $plugin): array
    {
        $modules = array_map(fn (array $module): string => "{$module['module']} (".($module['renderer'] ?? 'custom elements').')', $plugin['assetModules']);

        return ["{$plugin['id']} ({$plugin['name']})", implode(', ', [$plugin['version'] ?? 'no version', "schema {$plugin['schema']}", ...$modules])];
    }

    /** @param list<array{string, string}> $rows */
    private function rows(string $title, array $rows): void
    {
        if ($rows === []) {
            return;
        }
        $this->components->twoColumnDetail("<fg=green;options=bold>{$title}</>");
        foreach ($rows as [$name, $detail]) {
            $this->components->twoColumnDetail($name, $detail);
        }
        $this->newLine();
    }

    /** @param list<Finding> $findings */
    private function findings(array $findings): void
    {
        foreach ($findings as $finding) {
            $this->components->warn($finding->text);
        }
    }
}
