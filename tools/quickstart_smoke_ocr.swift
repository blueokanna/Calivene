import CoreML
import Foundation
import Vision

guard CommandLine.arguments.count == 2 else {
    FileHandle.standardError.write(Data("Usage: quickstart_smoke_ocr.swift <image>\n".utf8))
    exit(2)
}

let image = URL(fileURLWithPath: CommandLine.arguments[1])
let request = VNRecognizeTextRequest()
request.recognitionLevel = .accurate
request.recognitionLanguages = ["en-US"]
request.minimumTextHeight = 0.005

do {
    // Hosted runners may not expose the same accelerators as a physical Mac.
    if #available(macOS 14.0, *) {
        for (stage, devices) in try request.supportedComputeStageDevices {
            if let cpu = devices.first(where: { $0 is MLCPUComputeDevice }) {
                request.setComputeDevice(cpu, for: stage)
            }
        }
    } else {
        request.usesCPUOnly = true
    }

    try VNImageRequestHandler(url: image, options: [:]).perform([request])
    for observation in request.results ?? [] {
        if let candidate = observation.topCandidates(1).first {
            print(candidate.string)
        }
    }
} catch {
    FileHandle.standardError.write(Data("Vision OCR failed for \(image.path): \(error)\n".utf8))
    exit(1)
}
