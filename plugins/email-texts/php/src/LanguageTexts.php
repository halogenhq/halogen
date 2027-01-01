<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Halogen\Eloquent\Columns;
use Halogen\RichContent\MergeTags;
use Halogen\RichContent\RichContentRenderer;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Stores\StaleSave;
use Halogen\Stores\UpdatesRecords;
use Halogen\Stores\VersionsRecords;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Mail\Mailable;
use Illuminate\Support\Traits\Localizable;
use Illuminate\Validation\ValidationException;
use SortDirection;

/**
 * The texts of an email, one for each language of the plugin.
 *
 * @internal
 *
 * @extends RecordStore<LanguageText>
 *
 * @implements FindsRecords<LanguageText>
 * @implements UpdatesRecords<LanguageText>
 * @implements VersionsRecords<LanguageText>
 */
final class LanguageTexts extends RecordStore implements ChecksExistence, FindsRecords, UpdatesRecords, VersionsRecords
{
    use Localizable;

    protected string $model = LanguageText::class;

    /** @param class-string<Mailable&HasEmailText> $email */
    public function __construct(private readonly string $email, private readonly EmailTexts $plugin, private readonly StoredTexts $texts, private readonly Composer $composer) {}

    /** In the order that the plugin names the languages in, unless the user sorts them. */
    public function records(SourceQuery $query): SourcePage
    {
        $email = EmailText::of($this->email);
        $scope = $this->plugin->scope();
        $own = $this->texts->of($scope, $email->name);
        $applications = $scope === StoredTexts::APPLICATION ? [] : $this->texts->of(StoredTexts::APPLICATION, $email->name);
        $rows = [];
        foreach ($this->plugin->locales() as $locale => $language) {
            $rows[] = $this->text($email, $locale, $language, $own, $applications);
        }
        $direction = $query->sort['locale'] ?? null;
        if ($direction !== null) {
            usort($rows, fn (LanguageText $one, LanguageText $other): int => strcmp($one->locale, $other->locale));
            $rows = $direction === SortDirection::Descending ? array_reverse($rows) : $rows;
        }

        return new SourcePage(array_slice($rows, $query->offset(), $query->perPage), count($rows));
    }

    public function sortable(Columns $text): array
    {
        return [$text->locale];
    }

    /** @phpstan-impure */
    public function find(string $key): ?LanguageText
    {
        $locale = $this->plugin->localeOf($key);
        if ($locale === null) {
            return null;
        }
        $email = EmailText::of($this->email);
        $scope = $this->plugin->scope();

        return $this->text(
            $email,
            $locale,
            $this->plugin->locales()[$locale],
            $this->texts->fresh($scope, $email->name),
            $scope === StoredTexts::APPLICATION ? [] : $this->texts->fresh(StoredTexts::APPLICATION, $email->name),
        );
    }

    public function exists(string $key): bool
    {
        return $this->plugin->localeOf($key) !== null;
    }

    public function version(Model $text): string
    {
        return $text->version;
    }

    public function update(string $key, Model $text, ?string $version): LanguageText
    {
        $current = $this->find($key) ?? abort(404);
        if ($version !== null && $version !== $this->version($current)) {
            throw new StaleSave($current);
        }
        $email = EmailText::of($this->email);
        $wording = new Wording($text->subject, $text->body);
        // The form's rules refuse an unknown tag of the subject, and the editor drops one of the body.
        $refusals = Faults::of($email, $wording)->refusals();
        if ($refusals !== []) {
            throw ValidationException::withMessages($refusals);
        }
        $isSaved = $this->texts->save($this->plugin->scope(), $email->name, $current->locale, $wording, $current->own);
        $kept = $this->find($key) ?? abort(404);

        return $isSaved ? $kept : throw new StaleSave($kept);
    }

    /** How many of the team's texts aren't sent. */
    public function needingAttention(): int
    {
        $email = EmailText::of($this->email);

        return count(array_filter(
            $this->texts->of($this->plugin->scope(), $email->name),
            fn (StoredText $text): bool => $this->plugin->localeOf($text->locale) !== null && ! Faults::of($email, $text->wording)->isEmpty(),
        ));
    }

    /**
     * @param  list<StoredText>  $texts  The ones that the panel writes.
     * @param  list<StoredText>  $applications
     */
    private function text(EmailText $email, string $locale, string $language, array $texts, array $applications): LanguageText
    {
        $own = array_find($texts, fn (StoredText $text): bool => $text->isIn($locale));
        $others = array_values(array_filter($texts, fn (StoredText $text): bool => ! $text->isIn($locale)));
        // What goes out without a text of this language, as a send finds it.
        $default = $this->withLocale($locale, fn (): Wording => $this->composer->outgoing($email, [...$others, ...$applications]));
        $faults = $own === null ? null : Faults::of($email, $own->wording);
        $shown = fn (string $tag): string => '{{ '.($email->tags[$tag] ?? $tag).' }}';

        $text = new LanguageText([
            'locale' => $locale,
            'language' => __($language),
            'subject' => $own->wording->subject ?? $default->subject,
            'body' => $own->wording->body ?? $default->body,
            'state' => match (true) {
                $faults === null => TextState::Default,
                $faults->isEmpty() => TextState::Changed,
                default => TextState::NeedsAttention,
            },
            'updated_at' => $own?->updatedAt,
            'email' => $this->email,
            'version' => $own?->version() ?? '0',
            'notice' => $faults?->notice(),
            'default_subject' => MergeTags::fill($default->subject, $shown),
            'default_body' => RichContentRenderer::make()->mergeTagsUsing($shown)->toHtml($default->body)->toHtml(),
        ]);
        $text->own = $own;

        return $text;
    }
}
