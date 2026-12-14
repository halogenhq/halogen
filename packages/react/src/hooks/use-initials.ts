export function useInitials() {
    return (name: string) =>
        name
            .split(/\p{White_Space}+/u)
            .filter(Boolean)
            .slice(0, 2)
            .map((part) => part[0]?.toUpperCase())
            .join('');
}
