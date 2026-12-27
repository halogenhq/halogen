// Takes the place of the panel's in the card, which shows a number as it is stored rather than bring the numbering plan
// of every country.
export function PhoneNumber({ value }: { value: string }) {
    return <bdi dir="ltr">{value}</bdi>;
}
