import { Profiler, type ComponentType } from 'react';

const commits: string[] = [];

// `Part`, which adds its name to the commits as anything in it renders. A test mocks the part's module with it.
export function counted<P extends object>(Part: ComponentType<P>, nameOf: (props: P) => string) {
    return function Counted(props: P) {
        const name = nameOf(props);
        return (
            <Profiler id={name} onRender={() => commits.push(name)}>
                <Part {...props} />
            </Profiler>
        );
    };
}

// The parts that rendered since it was last asked, each once.
export function takeCommits() {
    return [...new Set(commits.splice(0))].sort();
}
