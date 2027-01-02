<?php

declare(strict_types=1);

namespace Halogen\Table;

/** @internal */
trait SummarizesValues
{
    /** Foots the column with what its values come to, over the page, over every record that the list keeps and over each group. */
    public function summarize(Summarizer ...$summarizers): self
    {
        array_push($this->summarizers, ...array_values($summarizers));

        return $this;
    }

    /** @return list<string> */
    private function summaryProblems(): array
    {
        return array_any($this->summarizers, fn (Summarizer $one): bool => $one instanceof Count && $one->countsIcons) ? ['counts icons(), which only an IconColumn draws.'] : [];
    }
}
