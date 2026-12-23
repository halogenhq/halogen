<?php

declare(strict_types=1);

namespace Halogen;

/**
 * Adds resources, pages, widgets, navigation items and asset modules to a panel, under an ID of its own:
 *
 *     final class Redirects implements Plugin
 *     {
 *         public function id(): string { return 'redirects'; }
 *
 *         public function schema(): int { return 1; }
 *
 *         public function register(Panel $panel): void
 *         {
 *             $panel->resources([RedirectResource::class]);
 *         }
 *     }
 *
 * The object holds what the application decides for one panel, and the plugin's resources and pages take it in their
 * constructors. The package's own service provider brings its configuration, migrations and listeners.
 */
interface Plugin
{
    /** Unique among the panel's plugins, in kebab case. */
    public function id(): string;

    /** The version of the schema that the plugin was built for, which this Halogen has to draw: {@see Panel::SCHEMA}. */
    public function schema(): int;

    /** Adds what the plugin brings with the panel's own setters. It sets no setting of one value that the panel sets too. */
    public function register(Panel $panel): void;
}
