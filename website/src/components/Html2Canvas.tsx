import html2canvas from "html2canvas";
import React from 'react';

// ref: https://blog.logrocket.com/export-react-components-as-images-html2canvas/
// noinspection JSUnusedGlobalSymbols
export default function Html2Canvas({children}: React.PropsWithChildren) {
    const exportRef = React.useRef<HTMLDivElement>(null);
    return <>
        <button onClick={() => {
            const element = exportRef.current;
            if (element) void exportAsImage(element, 'screenshot');
        }}>
            Take screenshot
        </button>
        <div ref={exportRef}>{children}</div>
    </>
}

const exportAsImage = async (element: HTMLElement, imageFileName: string) => {
    const canvas = await html2canvas(element);
    const image = canvas.toDataURL("image/png", 1.0);
    downloadImage(image, imageFileName);
};
const downloadImage = (blob: string, fileName: string) => {
    const fakeLink = window.document.createElement("a");
    fakeLink.download = fileName;
    fakeLink.href = blob;
    document.body.appendChild(fakeLink);
    fakeLink.click();
    document.body.removeChild(fakeLink);
    fakeLink.remove();
};
