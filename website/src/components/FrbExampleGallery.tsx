import React from 'react';
import useBaseUrl from '@docusaurus/useBaseUrl';

declare const _flutter: {
    loader: {
        loadEntrypoint(options: {
            onEntrypointLoaded(initializer: {
                initializeEngine(options: {hostElement: Element}): Promise<{runApp(): Promise<void>}>;
            }): Promise<void>;
        }): void;
    };
};

export default function ExampleGallery() {
    const scripts = [useBaseUrl('demo/enable-threads.js'), useBaseUrl('demo/flutter.js')];
    return (
        <div style={{position: 'relative', marginBottom: '12px'}}>
            <div id="flutter_host" style={{height: '500px', border: '1px solid #ccc'}}></div>
            <FlutterInitializer scripts={scripts}/>
        </div>
    )
}

class FlutterInitializer extends React.Component<{scripts: string[]}> {
    state = {
        loading: true,
    };

    componentDidMount = () => {
        const that = this;
        for (const src of this.props.scripts) {
            const script = document.createElement('script');
            script.src = src;
            document.body.appendChild(script);
        }

        window.addEventListener("load", function () {
            _flutter.loader.loadEntrypoint({
                onEntrypointLoaded: async function (engineInitializer) {
                    const hostElement = document.querySelector('#flutter_host');
                    if (!hostElement) return;
                    const appRunner = await engineInitializer.initializeEngine({hostElement});
                    await appRunner.runApp();
                    that.setState({loading: false})
                }
            });
        });
    }

    render() {
        return this.state.loading
            ? <div style={{
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                position: 'absolute',
                top: '0px',
                left: '0px',
                right: '0px',
                bottom: '0px',
            }}>
                <div style={{
                    display: 'flex',
                    flexDirection: 'row',
                    alignItems: 'center',
                }}>
                    <span>Loading...</span>
                    <div className="my-simple-spin" />
                </div>
            </div>
            : <></>
    }
}

