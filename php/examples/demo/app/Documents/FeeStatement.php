<?php

declare(strict_types=1);

namespace App\Documents;

use App\Mail\FeeStatementMail;
use App\Models\User;
use Carbon\CarbonImmutable;
use Halogen\Documents\Document;
use Halogen\Documents\DocumentDefinition;
use Halogen\Documents\KeptDocument;

/**
 * What the magazine owes a writer for the posts that came out in a month, in the writer's language. Accounts pays by the one
 * that was sent, so a fee that an editor corrects later needs another version.
 *
 * @extends Document<User>
 */
final class FeeStatement extends Document
{
    /** The newsroom's zone, by which a post belongs to a month, wherever the admin reads the panel. */
    private const string ZONE = 'Asia/Ho_Chi_Minh';

    public function ability(): string
    {
        return 'downloadFeeStatement';
    }

    public function definition(DocumentDefinition $document): DocumentDefinition
    {
        return $document->label(__('Monthly fee statement'))
            ->pluralLabel(__('Monthly fee statements'))
            ->emailLabel(__('Email fee statement'))
            ->remakeLabel(__('Make fee statement again'))
            ->view('documents.fee-statement')
            ->dataUsing($this->data(...))
            ->fileNameUsing(fn (User $writer, string $month): string => __(':name fee statement :month', ['name' => $writer->name, 'month' => $this->name($month)]))
            ->localeUsing(fn (User $writer): string => $writer->locale)
            ->keysUsing(__('Month'), $this->months(...))
            ->kept()
            ->recipientUsing(fn (User $writer): string => $writer->email)
            ->mailUsing(fn (User $writer, KeptDocument $file): FeeStatementMail => new FeeStatementMail($writer, $file));
    }

    /** @return array<string, mixed> */
    private function data(User $writer, string $month): array
    {
        $first = CarbonImmutable::parse("{$month}-01", self::ZONE);

        return [
            'writer' => $writer,
            'month' => $this->name($month),
            'zone' => self::ZONE,
            'posts' => $writer->posts()->whereNotNull('fee')->where('published', true)
                ->where('published_at', '>=', $first->utc())->where('published_at', '<', $first->addMonth()->utc())
                ->oldest('published_at')->oldest('id')->get(),
        ];
    }

    /**
     * The last 12 months that have ended, the newest first: a statement is kept, and posts still come out in the month under way.
     *
     * @return array<string, string>
     */
    private function months(): array
    {
        $first = CarbonImmutable::now(self::ZONE)->startOfMonth();
        $months = [];
        for ($ago = 1; $ago <= 12; $ago++) {
            $key = $first->subMonths($ago)->format('Y-m');
            $months[$key] = $this->name($key);
        }

        return $months;
    }

    /** `2026-12` as `12/2026`, which reads alike in English and in Vietnamese. */
    private function name(string $month): string
    {
        return implode('/', array_reverse(explode('-', $month)));
    }
}
