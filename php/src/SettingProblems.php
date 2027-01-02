<?php

declare(strict_types=1);

namespace Halogen;

/**
 * The application's settings of a feature that its panel leaves out. A plugin's may wait for the feature.
 *
 * @internal
 */
final class SettingProblems
{
    /** @return list<string> */
    public static function of(PanelDefinition $panel): array
    {
        $features = array_filter([
            'sets up the bell, and the panel has none: add databaseNotifications() to' => $panel->notifications->isStored ? null : ['databaseNotificationsPosition', 'databaseNotificationsPollingInterval', 'withoutDatabaseNotificationsPolling'],
            'prunes drafts that the panel doesn\'t keep: add collaborationDrafts() to' => $panel->collaboration->keepsDrafts ? null : ['collaborationDraftRetention'],
            'limits access tokens, and the panel has none: add accessTokens() to' => $panel->programs->hasTokens ? null : ['maxTokenLifetime'],
            'sets up the global search, and the panel has none: drop it, or withoutGlobalSearch(), from' => $panel->globalSearch->isDisabled ? ['globalSearchDebounce', 'globalSearchKeyBindings', 'withoutSplitGlobalSearchTerms'] : null,
            'goes with a logo, and the panel has none: add brandLogo() to' => isset($panel->shell['brandLogo']) ? null : ['darkModeBrandLogo', 'brandLogoHeight'],
        ]);
        $problems = [];
        foreach ($features as $lack => $settings) {
            foreach (array_filter($settings, $panel->plugins->isSetByHost(...)) as $setting) {
                $problems[] = "{$setting}() {$lack} the [{$panel->id}] panel.";
            }
        }

        return $problems;
    }
}
